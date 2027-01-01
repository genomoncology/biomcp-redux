"""Decide which substances are one drug, for scripts/drug_table.py.

Two substances are one drug only when a publisher's number joins them, no other publisher speaks
against it and FDA's structures prove it. Where FDA publishes no structure, two publishers must join them.
"""

import collections

from drug_structures import freed_parts, parts, size
from drug_table_sources import norm, spelling, the

ONE_PUBLISHER = "no structure, one publisher"


class Joins:
    """Which substances are one drug, and which publisher joined them or kept them apart."""

    def __init__(self, sources):
        self.s, self.memo, self.apart, self.refused = sources, {}, {}, set()
        self.rx_of = collections.defaultdict(set)
        for rxcui, uniis in sources.rx_unii.items():
            if len(uniis) == 1:
                self.rx_of[the(uniis)].add(rxcui)
        self.wet = collections.defaultdict(set)
        for unii, record in sources.substances.items():
            for dry in record["dry"]:
                self.wet[dry].add(unii)
        # The structures of single substances that are drugs themselves.
        self.whole = {the(own) for unii in sources.substances if self.is_drug_itself(unii) and len(own := self.parts(unii, False)) == 1}

    def rxcuis(self, unii):
        return self.rx_of.get(unii, set()) | set(self.s.substances[unii]["codes"]["RXCUI"])

    def is_ingredient(self, unii):
        return any("IN" in self.s.rx_kind.get(c, ()) for c in self.rxcuis(unii))

    def substance(self, rxcui):
        """FDA's substance for a RxNorm number: the one RxNorm carries, or else the one FDA gives.
        Where a number leads to several, the one of that very name or the one both sources join."""
        shown = norm(self.s.rx_name.get(rxcui, ""))
        for found in (self.s.rx_unii.get(rxcui, set()), self.s.by_rxcui.get(rxcui, set())):
            named = {u for u in found if norm(self.s.substances[u]["name"]) == shown}
            linked = {u for u in found if rxcui in self.s.substances[u]["codes"]["RXCUI"]}
            unii = the(found) or the(named) or the(linked)
            if unii:
                return unii
        return None

    def dry(self, unii):
        return min((u for u in self.s.substances[unii]["dry"] if u in self.s.substances), default=unii)

    def active(self, unii):
        return {self.dry(u) for u in self.s.substances[unii]["active"] if u in self.s.substances}

    def numbered(self, unii):
        codes = self.s.substances[unii]["codes"]
        return bool(codes["INN"] or codes["USAN"] or self.rxcuis(unii))

    def candidates(self, unii):
        """The drugs a form may belong to, in the order the publishers are asked."""
        record, known = self.s.substances[unii], self.s.substances
        salts = {u for u in record["salt_of"] if u in known}
        if len(salts) == 1:
            yield the(salts), "FDA salt"
        for parent in sorted(self.rx_parents(unii)):
            yield parent, "RxNorm form"
        if self.dry(unii) != unii:
            yield self.dry(unii), "FDA hydrate"
        parts = {u for u in record["active"] if u in known}
        if len(parts) == 1 and unii not in parts:
            yield the(parts), "FDA active part"

    def rx_ingredients(self, unii):
        return {parent for rxcui in self.rxcuis(unii) for parent in self.s.rx_links.get((rxcui, "form_of"), ())}

    def rx_parents(self, unii):
        return {self.substance(parent) for parent in self.rx_ingredients(unii)} - {None, unii}

    def agreed(self, unii, parent):
        """Both FDA and RxNorm join the two by number."""
        form, drug = self.s.substances[unii], self.s.substances[parent]
        fda = (parent in form["salt_of"] | form["active"] | form["dry"] or unii in drug["dry"]
               or bool(self.active(unii) & (self.active(parent) | {parent, self.dry(parent)})))
        return fda and self.dry(parent) in {self.dry(u) for u in self.rx_parents(unii)}

    def parts(self, unii, mirror=True):
        """The separate parts of FDA's structure, water aside."""
        smiles = self.s.substances[unii]["smiles"]
        return parts(smiles, mirror) - parts("O", mirror) if smiles else frozenset()

    def is_drug_itself(self, unii):
        codes = self.s.substances[unii]["codes"]
        return bool(codes["INN"] or codes["USAN"] or unii in self.s.sold or self.is_ingredient(unii))

    def against(self, unii, parent):
        """What FDA's structures say against the join, or None: the parent must be a part of the form."""
        form, drug, agreed = self.parts(unii, False), self.parts(parent, False), self.agreed(unii, parent)
        if not form or not drug:
            return None if agreed else ONE_PUBLISHER
        if form == drug:
            return None
        main = max(drug, key=lambda part: (size(part), part))
        if main not in form:
            smiles = self.s.substances[unii]["smiles"]
            if agreed and any(part.split(":")[1:] == main.split(":")[1:] for part in form):
                return None  # fluorescein closes a ring that its salt opens
            return None if len(drug) == 1 and main in freed_parts(smiles) else "structure: not a part"
        if agreed:
            return None
        if not drug <= form:
            return "structure: another salt"
        bigger = {part for part in form if size(part) > size(main)}
        if bigger and (bigger & self.whole or parent not in self.active(unii) | self.s.substances[unii]["active"]):
            return "structure: a small partner"
        if not self.parts(parent) <= self.parts(unii):
            kinds = {self.s.substances[u]["mirror"] for u in (unii, parent)}
            if kinds == {"ABSOLUTE"} or kinds == {"ABSOLUTE", "RACEMIC"}:
                return "structure: another mirror form"
        return None

    def named_after_another(self, unii, parent):
        """FDA's name for the form opens with FDA's name of a drug that its structure doesn't hold:
        FDA's record of linrodostat dimesylate holds masupirdine."""
        words = spelling(self.s.substances[unii]["name"]).split()
        held = {part for u in (unii, parent) for part in self.parts(u, False) | freed_parts(self.s.substances[u]["smiles"])}
        for end in range(len(words) - 1, 0, -1):
            if found := self.s.official.get("".join(words[:end]), {}).get(" ".join(words[:end])):
                owns = [self.parts(u, False) for u in found if not self.s.substances[u]["element"] and self.is_drug_itself(u)]
                return bool(held and owns) and all(own and not own & held for own in owns)
        return False

    def inn(self, unii):
        """WHO's numbers for a substance, its anhydrous form and its hydrates."""
        dry = self.dry(unii)
        return {code for u in {unii, dry} | self.wet.get(dry, set()) for code in self.s.substances[u]["codes"]["INN"]}

    def own_inn(self, unii):
        """A form with an INN that the drug behind it, another structure, doesn't have: azilsartan medoxomil."""
        mine, own = self.inn(unii), self.parts(unii, False)
        return bool(mine) and any(not mine & self.inn(behind) and self.parts(behind, False) not in (own, frozenset())
                                  for behind, _ in self.candidates(unii))

    def refusal(self, unii, parent, by):
        """The publisher's fact that speaks against the join, or None."""
        form, drug = self.s.substances[unii], self.s.substances[parent]
        if drug["element"]:
            return "single element"
        if form["isotopes"] != drug["isotopes"]:
            return "FDA isotope"
        if by == "FDA hydrate":
            return self.against(unii, parent)
        rx_parents = {self.dry(u) for u in self.rx_parents(unii)}
        rx_ingredients, rx_its = self.rx_ingredients(unii), self.rxcuis(parent) | self.rx_ingredients(parent)
        if by == "FDA active part" or by == "FDA salt" and not form["active"]:
            if not self.numbered(parent):
                return "part without a number"
            if form["codes"]["INN"] and not drug["codes"]["INN"]:
                return "WHO INN"
        mine, its = self.active(unii), self.active(parent)
        if unii in form["active"] or mine and not mine & (its | {parent, self.dry(parent)}):
            # Perindoprilat is what the body makes of perindopril; FDA states it for the salt alone.
            if its or not any(self.parts(u, False) and self.parts(u, False) <= freed_parts(drug["smiles"]) for u in mine):
                return "FDA active part"
        # FDA may not number RxNorm's ingredient; then a shared number or its name tells: valproate, sofpironium.
        its = rx_its | {p for p in rx_ingredients if norm(self.s.rx_name.get(p, "")) in map(norm, drug["all_names"])}
        split = rx_parents and not self.own_inn(parent) or not rx_ingredients & its
        if rx_ingredients and self.dry(parent) not in rx_parents and split:
            return "RxNorm parent"  # edetate calcium isn't edetic acid
        mine, its = set(form["codes"]["INN"]), self.inn(parent)
        if mine and its and not mine & its:
            return "WHO INN"
        mine, its = set(form["codes"]["WHO-ATC"]), set(drug["codes"]["WHO-ATC"])
        if not rx_parents and mine and its and not mine & its:
            return "WHO ATC"
        if self.named_after_another(unii, parent):
            return "FDA name of another drug"
        return self.against(unii, parent)

    def parent(self, unii):
        """The drug a form belongs to and who joined them. Once FDA's active part has refused one parent,
        only a separate part of FDA's structure may follow: fospropofol disodium isn't propofol."""
        if self.is_ingredient(unii):
            dry = self.dry(unii)
            return (dry, "FDA hydrate") if dry != unii and self.rxcuis(dry) & self.rxcuis(unii) else None
        self.apart.pop(unii, None)
        blocked = False
        # A salt of a form with an INN of its own follows that form.
        for parent, by in sorted(
                self.candidates(unii), key=lambda link: link[1] == "FDA active part" or not self.own_inn(link[0])):
            why = self.refusal(unii, parent, by)
            if not why and blocked and not self.parts(parent, False) & self.parts(unii, False):
                why = "structure: not a part"
            if not why:
                self.apart.pop(unii, None)
                return parent, by
            self.refused.add((unii, parent, by, why))
            blocked |= why == "FDA active part"
            self.apart.setdefault(unii, (parent, by, why))
        wet = {u for u in self.wet.get(unii, ()) if self.is_ingredient(u) and not self.against(unii, u)}
        if len(wet) != 1:
            return None
        self.apart.pop(unii, None)
        return the(wet), "FDA hydrate"

    def drug(self, item):
        """The drug a substance belongs to; an NCI entry stands for itself."""
        if item not in self.memo:
            chain, by = [item], None
            while chain[-1] in self.s.substances:
                step = self.parent(chain[-1])
                if not step or step[0] in chain:
                    break
                by = by or step[1]
                chain.append(step[0])
            self.memo[item] = (chain[-1], by)
        return self.memo[item][0]

    def is_drug(self, item):
        """A product, an INN, a USAN, a RxNorm number, or one of NCI's pharmacologic substances."""
        if item not in self.s.substances:
            return True
        codes = self.s.substances[item]["codes"]
        return (self.numbered(item) or item in self.s.sold
                or not (item in self.targets() and self.s.substances[item]["class"] == "protein") and any(c in self.s.ncit for c in codes["NCI_THESAURUS"]))

    def targets(self):
        if not hasattr(self, "_targets"):
            self._targets = {target for actions in self.s.actions.values() for target, _ in actions}
        return self._targets

    def related(self, one, other):
        if one not in self.s.substances or other not in self.s.substances:
            return False
        a, b = self.s.substances[one], self.s.substances[other]
        return (self.apart.get(one, ("",))[0] == other or self.apart.get(other, ("",))[0] == one or other in a["active"] | a["salt_of"] or one in b["active"] | b["salt_of"]
                or bool(self.active(one) & self.active(other)) or self.dry(one) == self.dry(other))

    def nearly_one(self, one, other):
        """Only the missing structure keeps the two apart."""
        return any(self.apart.get(a, ("",))[0] == b and self.apart[a][2] == ONE_PUBLISHER for a, b in ((one, other), (other, one)))


def evidence(joins):
    """A line for each link a publisher states between two drugs: kept or refused, and on what ground.
    An "error" is an FDA link that FDA's own structure, name or active part contradicts."""
    def line(verdict, unii, parent, by, why):
        records = joins.s.substances
        sold = "on sale" if unii in joins.s.sold else ""
        return "\t".join((verdict, unii, records[unii]["name"], sold, by, parent, records[parent]["name"], why))

    for unii in joins.s.substances:
        if step := joins.parent(unii):
            parent, form, drug = step[0], joins.parts(unii, False), joins.parts(step[0], False)
            ground = ("both publishers, no structure" if not form or not drug else "the same but for water" if form == drug
                      else "a part of the structure" if form & drug else "freed from an ester")
            yield line("kept", unii, *step, ground)
    for unii, parent, by, why in joins.refused:
        wrong = by.startswith("FDA") and by != "FDA hydrate" and len(joins.parts(unii, False)) > 1 and why in (
            "structure: not a part", "structure: a small partner", "FDA active part", "FDA name of another drug")
        yield line("error" if wrong else "refused", unii, parent, by, why)
