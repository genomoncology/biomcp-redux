"""Build the table that decides which drug a name means (sdlc/initiatives/drug-names.md).

Usage: python3 scripts/drug_table.py build FOLDER [--download] [--output FILE]
       python3 scripts/drug_table.py check [--today YYYY-MM-DD]

build reads the publishers' files from FOLDER, writes the table that BioMCP ships and prints what
changed since the last one. --download first fetches the files into FOLDER (about 500 MB).
check, which a release runs, stops when a file behind the table is older than two months.

Every rule about drug names lives here; the program only looks names up. Two substances are one
drug only when a publisher's number joins them and no other publisher speaks against it.
"""

import argparse
import collections
import datetime
import io
import json
from pathlib import Path
import re
import shutil
import sys
import urllib.parse
import urllib.request
import zipfile

TABLE = Path(__file__).resolve().parents[1] / "crates/biomcp-adapters/src/drug_table/table.zip"
OLDEST_DAYS = 62
OPENFDA = "https://download.open.fda.gov/"
FILES = {
    "substances": ("other-substance-0001-of-0001.json.zip", OPENFDA + "other/substance/other-substance-0001-of-0001.json.zip"),
    "ndc": ("drug-ndc-0001-of-0001.json.zip", OPENFDA + "drug/ndc/drug-ndc-0001-of-0001.json.zip"),
    "drugsfda": ("drug-drugsfda-0001-of-0001.json.zip", OPENFDA + "drug/drugsfda/drug-drugsfda-0001-of-0001.json.zip"),
    "ema": ("ema-medicines.json", "https://www.ema.europa.eu/en/documents/report/medicines-output-medicines_json-report_en.json"),
    "rxnorm": ("RxNorm_full_prescribe_current.zip", "https://download.nlm.nih.gov/rxnorm/RxNorm_full_prescribe_current.zip"),
    "ncit": ("Thesaurus.FLAT.zip", "https://evs.nci.nih.gov/ftp1/NCI_Thesaurus/Thesaurus.FLAT.zip"),
    "uniprot": ("uniprot.json", "https://rest.uniprot.org/uniprotkb/accessions?"),
}
CREDITS = {
    "substances": "FDA substances, openFDA, CC0",
    "ndc": "FDA National Drug Code Directory, openFDA, CC0",
    "drugsfda": "Drugs@FDA, openFDA, CC0",
    "ema": "Source: European Medicines Agency, list of medicines",
    "rxnorm": "RxNorm Current Prescribable Content, U.S. National Library of Medicine",
    "ncit": "NCI Thesaurus, National Cancer Institute, CC BY 4.0",
    "uniprot": "UniProt, CC BY 4.0, read to check the targets' numbers",
}
# FDA marks the names it has only from these licensed books.
LICENSED = {"WHO-DD", "MI", "MART.", "MERCK INDEX"}
# How a source gives a name. The letters are the table's; drug_table/mod.rs spells them out.
KINDS = {"of": "o", "cn": "c", "cd": "d"}
LISTS = {"ndc": "N", "drugsfda": "D", "ema": "E"}
RXNORM_PRODUCT = "P"
LONGER = "+"


def spelling(text):
    """The words of a name. Capitals and punctuation don't count; plus and minus signs do."""
    text = text.replace("(+/-)", "±").replace("(-)", "−").lower()
    return " ".join("".join(c if c.isalnum() or c in "+±−" else " " for c in text).split())


def norm(text):
    """A name as the table looks it up: its hyphens and spaces don't count either."""
    return spelling(text).replace(" ", "")


def clean(name):
    """An FDA name without its markup and its closing [SOURCE] marks."""
    return re.sub(r"\s*\[[^\]]*\]\s*$", "", re.sub(r"<[^>]+>", "", name))


def the(values):
    """The single value, or None."""
    return next(iter(values)) if len(values) == 1 else None


def one_file(path):
    archive = zipfile.ZipFile(path)
    return archive.open(archive.namelist()[0])


class Sources:
    """The publishers' files, reduced to what the rules read."""

    def __init__(self, folder):
        self.folder, self.dates = folder, {}
        self.read_substances()
        self.read_products()
        self.read_rxnorm()
        self.read_ncit()

    def path(self, source):
        return self.folder / FILES[source][0]

    def openfda(self, source):
        data = json.load(one_file(self.path(source)))
        self.dates[source] = data["meta"]["last_updated"]
        return data["results"]

    def read_substances(self):
        self.substances, self.names = {}, collections.defaultdict(set)
        self.by_ncit = collections.defaultdict(set)
        self.by_rxcui = collections.defaultdict(set)
        self.official = collections.defaultdict(lambda: collections.defaultdict(set))
        self.actions = collections.defaultdict(set)
        for record in self.openfda("substances"):
            unii = record.get("unii")
            if not unii or record.get("substance_class") == "concept":
                continue
            codes, links = collections.defaultdict(list), collections.defaultdict(set)
            for code in record.get("codes", []):
                if code.get("type") == "PRIMARY":
                    codes[code.get("code_system")].append(code["code"])
            for link in record.get("relationships", []):
                other = (link.get("related_substance") or {}).get("unii")
                kind = link.get("type") or ""
                if other:
                    links[kind].add(other)
                    if kind.startswith("TARGET->"):
                        self.actions[unii].add((other, kind[8:].lower()))
                    elif kind.endswith("->TARGET"):
                        self.actions[other].add((unii, kind[:-8].lower()))
            names = record.get("names") or [{"name": unii}]
            smiles = (record.get("structure") or {}).get("smiles") or ""
            shown = clean(next((n["name"] for n in names if n.get("display_name")), names[0]["name"]))
            self.substances[unii] = {
                "name": shown, "class": record.get("substance_class"), "codes": codes,
                "active": links["ACTIVE MOIETY"], "salt_of": links["PARENT->SALT/SOLVATE"] - {unii},
                "dry": links["ANHYDROUS->SOLVATE"] - {unii},
                "isotopes": set(re.findall(r"\[(\d+[A-Z][a-z]?)", smiles)),
                "element": bool(re.fullmatch(r"\[?\d*[A-Z][a-z]?[-+\d]*\]?", smiles)),
                "all_names": {clean(n["name"]) for n in names},
            }
            for code in codes["NCI_THESAURUS"]:
                self.by_ncit[code].add(unii)
            for code in codes["RXCUI"]:
                self.by_rxcui[code].add(unii)
            for n in names:
                mark = re.search(r"\[([^\]]*)\]\s*$", n["name"])
                kind = "o" if n.get("display_name") else KINDS.get(n.get("type"))
                key = norm(clean(n["name"]))
                if kind and key and len(n["name"]) < 120 and not (mark and mark[1] in LICENSED):
                    self.names[key].add((unii, kind))
                    if kind == "o":
                        self.official[key][spelling(clean(n["name"]))].add(unii)

    def read_products(self):
        """Brands with their ingredients as each list states them: brand -> {ingredient lists}."""
        self.products = {source: collections.defaultdict(set) for source in LISTS}
        self.kits, self.sold = set(), set()

        def add(source, brand, *ingredients):
            brand = re.sub(r"\s*\([^()]*\)\s*$", "", brand or "")  # TRIKAFTA (COPACKAGED)
            if norm(brand) and all(ingredients) and ingredients:
                self.products[source][brand].add(ingredients)

        for product in self.openfda("ndc"):
            if product.get("marketing_category") == "UNAPPROVED HOMEOPATHIC":
                continue
            ingredients = tuple(sorted({i["name"] for i in product.get("active_ingredients") or []}))
            add("ndc", product.get("brand_name"), ingredients)
            if not ingredients:
                self.kits.add(norm(product.get("brand_name") or ""))
            if "HUMAN" in (product.get("product_type") or ""):
                self.sold.update((product.get("openfda") or {}).get("unii") or [])
        for application in self.openfda("drugsfda"):
            for product in application.get("products", []):
                names = {i["name"] for i in product.get("active_ingredients") or [] if i.get("name")}
                add("drugsfda", product.get("brand_name"), tuple(sorted(names)))
        ema = json.loads(self.path("ema").read_text(encoding="utf-8"))
        self.dates["ema"] = ema["meta"]["timestamp"][:10]
        for row in ema["data"]:
            if row["category"] == "Human":
                columns = [tuple(sorted({i.strip() for i in row[c].split(";") if i.strip()}))
                           for c in ("international_non_proprietary_name_common_name", "active_substance")]
                add("ema", re.sub(r" \(previously.*", "", row["name_of_medicine"]), *filter(None, columns))

    def read_rxnorm(self):
        archive = zipfile.ZipFile(self.path("rxnorm"))

        def rows(ending):
            member = next(m for m in archive.infolist() if m.filename.endswith(ending))
            self.dates["rxnorm"] = datetime.date(*member.date_time[:3]).isoformat()
            return (line.split("|") for line in io.TextIOWrapper(archive.open(member), "utf-8"))

        self.rx_kind, self.rx_name = collections.defaultdict(set), {}
        self.rx_names, self.rx_unii = collections.defaultdict(set), collections.defaultdict(set)
        self.rx_links = links = collections.defaultdict(set)
        packs, labels, labelled = {}, {}, collections.defaultdict(set)
        for row in rows("RXNCONSO.RRF"):
            rxcui, atom, source, kind, code, name = row[0], row[7], row[11], row[12], row[13], row[14]
            if source == "MTHSPL":  # FDA's product labels, as RxNorm carries them
                labels[atom] = code if kind == "SU" else rxcui
                if kind == "SU" and code in self.substances:
                    self.rx_unii[rxcui].add(code)
            if source != "RXNORM":
                continue
            if kind in ("IN", "PIN", "MIN", "BN", "SBD", "SCD", "SBDC", "SCDC", "BPCK", "GPCK"):
                self.rx_kind[rxcui].add(kind)
            if kind in ("IN", "PIN", "MIN", "BN"):
                self.rx_names[norm(name)].add((rxcui, kind))
                self.rx_name.setdefault(rxcui, name)
            if kind == "BPCK" and "[" in name:
                packs[rxcui] = name.rsplit("[", 1)[1].rstrip("]")
        for row in rows("RXNREL.RRF"):
            if row[7] == "has_active_ingredient":
                labelled[labels[row[5]]].add(labels[row[1]])
            elif row[0] in self.rx_kind and row[4] in self.rx_kind:
                links[row[4], row[7]].add(row[0])

        def contents(rxcui):
            """A product's ingredients, in the precise form where RxNorm names one."""
            found = links.get((rxcui, "has_precise_ingredient")) or {
                i for i in links.get((rxcui, "has_ingredient"), ()) if "IN" in self.rx_kind[i]}
            return found or {i for link in ("consists_of", "contains", "tradename_of")
                             for part in links.get((rxcui, link), ()) for i in contents(part)}

        # A form without FDA's number has the one on the labels of the products that hold it alone.
        self.rx_labelled = collections.defaultdict(set)
        for product, uniis in labelled.items():
            alone = the(contents(product)) if len(uniis) == 1 else None
            if alone and self.substances.keys() >= uniis:
                self.rx_labelled[alone] |= uniis
        self.rx_brands = collections.defaultdict(set)
        brands = [(self.rx_name[brand], product) for brand, kinds in self.rx_kind.items() if "BN" in kinds
                  for product in links.get((brand, "ingredient_of"), ()) if self.rx_kind[product] & {"SBD", "BPCK"}]
        for name, product in brands + [(name, pack) for pack, name in packs.items()]:
            if found := contents(product):
                self.rx_brands[norm(name)].add(frozenset(found))

    def read_ncit(self):
        member = zipfile.ZipFile(self.path("ncit")).infolist()[0]
        self.dates["ncit"] = datetime.date(*member.date_time[:3]).isoformat()
        rows = [line.rstrip("\n").split("\t") for line in io.TextIOWrapper(one_file(self.path("ncit")), "utf-8")]
        rows = [row for row in rows if "Retired_Concept" not in row[6]]
        children = collections.defaultdict(set)
        for row in rows:
            for parent in row[2].split("|"):
                children[parent].add(row[0])
        drugs, waiting = set(), ["C1909"]  # Pharmacologic Substance
        while waiting:
            code = waiting.pop()
            if code not in drugs:
                drugs.add(code)
                waiting += children[code]
        self.ncit = {}
        for row in rows:
            types = row[7] if len(row) > 7 else ""
            if row[0] in drugs or any(t in types for t in ("Pharmacologic Substance", "Clinical Drug", "Antibiotic")):
                synonyms = row[3].split("|")
                self.ncit[row[0]] = {"name": synonyms[0], "members": children[row[0]]}
                for synonym in synonyms:
                    if norm(synonym):
                        self.names[norm(synonym)].add((row[0], "n"))


class Joins:
    """Which substances are one drug, and which publisher joined them or kept them apart."""

    def __init__(self, sources):
        self.s, self.memo, self.apart = sources, {}, {}
        self.rx_of = collections.defaultdict(set)
        for rxcui, uniis in sources.rx_unii.items():
            if len(uniis) == 1:
                self.rx_of[the(uniis)].add(rxcui)
        self.wet = collections.defaultdict(set)
        for unii, record in sources.substances.items():
            for dry in record["dry"]:
                self.wet[dry].add(unii)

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
        for rxcui in sorted(self.rxcuis(unii)):
            for parent in sorted(self.s.rx_links.get((rxcui, "form_of"), ())):
                found = self.substance(parent)
                if found and found != unii:
                    yield found, "RxNorm form"
        if self.dry(unii) != unii:
            yield self.dry(unii), "FDA hydrate"
        parts = {u for u in record["active"] if u in known}
        if len(parts) == 1 and unii not in parts:
            yield the(parts), "FDA active part"

    def refusal(self, unii, parent, by, rx_parents):
        """The publisher's fact that speaks against the join, or None."""
        form, drug = self.s.substances[unii], self.s.substances[parent]
        if drug["element"]:
            return "single element"
        if form["isotopes"] != drug["isotopes"]:
            return "FDA isotope"
        if by == "FDA active part" or by == "FDA salt" and not form["active"]:
            if not self.numbered(parent):
                return "part without a number"
            if form["codes"]["INN"] and not drug["codes"]["INN"]:
                return "WHO INN"
        if by != "FDA hydrate":
            mine, its = self.active(unii), self.active(parent)
            if unii in form["active"] or mine and its and not mine & (its | {parent, self.dry(parent)}):
                return "FDA active part"
            if rx_parents and self.dry(parent) not in rx_parents:
                return "RxNorm parent"
        if not rx_parents:
            for system, said in (("INN", "WHO INN"), ("WHO-ATC", "WHO ATC")):
                mine, its = set(form["codes"][system]), set(drug["codes"][system])
                if mine and its and not mine & its:
                    return said
        return None

    def parent(self, unii):
        if self.is_ingredient(unii):
            dry = self.dry(unii)
            return (dry, "FDA hydrate") if dry != unii and self.rxcuis(dry) & self.rxcuis(unii) else None
        found = list(self.candidates(unii))
        rx_parents = {self.dry(u) for u, by in found if by == "RxNorm form"}
        for parent, by in found:
            why = self.refusal(unii, parent, by, rx_parents)
            if not why:
                self.apart.pop(unii, None)
                return parent, by
            self.apart.setdefault(unii, (parent, why))
        wet = {u for u in self.wet.get(unii, ()) if self.is_ingredient(u)}
        return (the(wet), "FDA hydrate") if len(wet) == 1 else None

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
        return (other in a["active"] | a["salt_of"] or one in b["active"] | b["salt_of"]
                or bool(self.active(one) & self.active(other)) or self.dry(one) == self.dry(other))


class Names:
    """What each name means: {drugs: (how each source says it, the forms it names)}."""

    def __init__(self, sources, joins):
        self.s, self.j = sources, joins
        self.official, self.common = ({key: found for key, items in sources.names.items()
                                       if (found := {item for item, k in items if k == kind})} for kind in "oc")
        self.brands = {source: collections.defaultdict(set) for source in LISTS}
        self.longer = collections.defaultdict(set)
        for source, brands in sources.products.items():
            for brand, contents in brands.items():
                self.brands[source][norm(brand)] |= contents
                words = re.split(r"[^\w+]+", brand)
                for end in range(1, len(words)):
                    self.longer[norm("".join(words[:end]))].add((source, brand))

        # RxNorm ingredients with a form that is a drug of its own: a form without a number may be another one.
        self.split = {parent for (form, link), parents in sources.rx_links.items() if link == "form_of"
                      for parent in parents if (unii := joins.substance(form)) and (drug := joins.substance(parent))
                      and joins.drug(unii) != joins.drug(drug)}

    def keys(self):
        found = set(self.s.names) | set(self.s.rx_names) | set(self.s.rx_brands)
        found |= {key for brands in self.brands.values() for key in brands}
        return sorted((found | {key for key in self.longer if self.knows_brand(key)}) - {""})

    def knows_brand(self, key):
        """RxNorm lists the name as a brand, or NCI lists it at all."""
        return (any(kind == "BN" for _, kind in self.s.rx_names.get(key, ()))
                or any(kind == "n" for _, kind in self.s.names.get(key, ())))

    def of_rxnorm(self, rxcui):
        """The substance behind a RxNorm number. A form that FDA doesn't number, such as abobotulinumtoxinA,
        is the substance on its products' labels, or its ingredient, and keeps RxNorm's name.
        A label counts only when RxNorm ties its substance to the same ingredient."""
        if unii := self.numbered(rxcui):
            return {(unii, "")}
        parent = the(self.s.rx_links.get((rxcui, "form_of"), ()))
        unii = the(self.s.rx_labelled.get(rxcui, ()))
        family = {parent} | self.s.rx_links.get((parent, "has_form"), set())
        if parent and not any(unii in self.s.rx_unii.get(code, ()) for code in family):
            unii = None if parent in self.split else self.numbered(parent)
        return {(unii, self.s.rx_name[rxcui])}

    def numbered(self, rxcui):
        """FDA's substance for a RxNorm number, or the one with that very official name."""
        name = self.s.rx_name.get(rxcui, "")
        return self.j.substance(rxcui) or the(self.s.official.get(norm(name), {}).get(spelling(name), ()))

    def ingredient(self, name):
        """The substances an ingredient's name in a product list means, all of one drug; else the words."""
        key = norm(name)
        spelled = self.s.official.get(key, {}).get(spelling(name))
        found = spelled or self.official.get(key) or self.common.get(key) or {
            item for item, _ in self.s.names.get(key, ()) if item in self.s.substances}
        found = {(unii, "") for unii in found}
        if not found:
            found = {part for rxcui, kind in self.s.rx_names.get(key, ()) if kind != "BN"
                     for part in self.of_rxnorm(rxcui) if part[0]}
        if not found:
            found = {(i, "") for i, _ in self.s.names.get(key, ()) if norm(self.s.ncit[i]["name"]) == key}
        for keep in (self.j.is_ingredient, lambda drug: norm(self.s.substances[drug]["name"]) == key):
            drugs = {self.j.drug(item) for item, _ in found}
            if len(drugs) > 1:
                kept = {drug for drug in drugs if drug in self.s.substances and keep(drug)}
                if len(kept) == 1:
                    found = {part for part in found if self.j.drug(part[0]) in kept}
        return found if len({self.j.drug(item) for item, _ in found}) == 1 else None

    def pieces(self, name):
        """The ingredients of a name that lists several, when every one is known."""
        found = [self.ingredient(piece) for piece in re.split(r"[,;/] ?", name)]
        return set().union(*found) if len(found) > 1 and all(found) else None

    def contents(self, ingredients):
        return {part for name in ingredients for part in self.ingredient(name) or self.pieces(name) or {(None, name)}}

    def drugs(self, parts):
        return frozenset(self.j.drug(item) if item else "=" + norm(words) for item, words in parts)

    def product_readings(self, brands, mark=""):
        """Each product list's contents for the brands, by (source, brand)."""
        out = {}
        for source, key in sorted(brands):
            columns = self.s.products[source][key] if mark else self.brands[source].get(key, ())
            for lists in sorted(columns):
                # EMA's second column, the active substance, counts where the first leads nowhere.
                tries = [self.contents(ingredients) for ingredients in lists]
                parts = next((p for p in tries if all(item for item, _ in p)), tries[0])
                self.hear(out, parts, LISTS[source] + mark)
        return out

    def hear(self, out, parts, how):
        said, forms = out.setdefault(self.drugs(parts), (set(), set()))
        said.add(how)
        forms |= parts

    def product(self, key):
        out = self.product_readings([(source, key) for source in LISTS])
        for contents in sorted(self.s.rx_brands.get(key, ()), key=sorted):
            parts = {part for c in contents for part in self.of_rxnorm(c)}
            drugs = self.drugs(parts)
            same = next((d for d in out if len(d) == len(drugs)
                         and all(any(a == b or self.j.related(a, b) for b in d) for a in drugs)), None)
            if same and same != drugs:
                out[same][0].add(RXNORM_PRODUCT)
            else:
                self.hear(out, parts, RXNORM_PRODUCT)
        return self.named(out)

    def named(self, out):
        """Contents the table can't name don't stand beside contents it can."""
        good = {drugs: heard for drugs, heard in out.items() if not any(d.startswith("=") for d in drugs)}
        return good or out

    def spellings(self, key):
        """Official names of different drugs that differ only in a space, such as cyclosporin E."""
        spelled = self.s.official.get(key, {})
        drugs = [frozenset(map(self.j.drug, uniis)) for uniis in spelled.values()]
        return {} if len(set(drugs)) < 2 else spelled

    def readings(self, key, spelled=None):
        s, j = self.s, self.j
        known = spelled or self.official.get(key) or self.common.get(key, set())
        own = {u for u in known if j.is_drug(j.drug(u)) or j.is_drug(u)}
        official = key in self.official
        out = {} if official and own else self.product(key)
        for unii in sorted(own):
            self.hear(out, {(unii, "")}, "o" if official else "c")
        if spelled and out:
            return out

        def add(parts, how):
            """A further source's reading, unless it is a relative of one that stands."""
            for drug in sorted({drug for item, _ in parts if j.is_drug(drug := j.drug(item))}):
                if frozenset([drug]) in out:
                    out[frozenset([drug])][0].add(how)
                elif not any(drug in drugs or any(j.related(drug, d) for d in drugs) for drugs in out):
                    self.hear(out, {part for part in parts if j.drug(part[0]) == drug}, how)

        found = sorted(s.names.get(key, ()))
        add({(i, "") for i, kind in found if kind == "d"}, "d")
        concepts, unnumbered = [i for i, kind in found if kind == "n"], None
        add({(u, "") for i in concepts for u in s.by_ncit.get(i, ())}, "n")
        for rxcui, kind in sorted(s.rx_names.get(key, ())):
            if kind != "BN":
                parts = self.of_rxnorm(rxcui)
                if the(parts)[0]:
                    add(parts, "r")
                elif kind != "MIN":
                    unnumbered = parts
            elif not out:
                parents = s.rx_links.get((rxcui, "tradename_of"), ())
                if len(parents) == 1:
                    add(self.of_rxnorm(the(parents)), "b")
        if not out or all(said == {"d"} for said, _ in out.values()):
            for i in concepts:
                if not s.by_ncit.get(i):
                    # NCI names a combination by its ingredients: Cabotegravir/Rilpivirine.
                    self.hear(out, self.pieces(s.ncit[i]["name"]) or {(i, "")}, "n")
        if unnumbered and not out:
            self.hear(out, unnumbered, "r")
        if self.knows_brand(key) and all(the(d) in s.ncit and not s.ncit[the(d)]["members"] for d in out):
            out.update(self.named(self.product_readings(self.longer.get(key, ()), LONGER)))
        # A list states all of a brand; another source may hang the brand on one of its parts.
        lists = set(LISTS.values()) | {RXNORM_PRODUCT}
        full = [drugs for drugs in out if len(drugs) > 1]
        for drugs in [d for d in out if len(d) == 1 and not out[d][0] & lists]:
            if any(drugs < whole or any(j.related(the(drugs), d) for d in whole) for whole in full):
                del out[drugs]
        return out

    def rows(self, key, spelled=None):
        """The readings as the table holds them: (how each source says it, the parts)."""
        # "!": FDA calls the brand a kit without naming its contents, and only EMA names any.
        out = [("".join(sorted(said)) + "!" * (said == {"E"} and key in self.s.kits), parts)
               for said, parts in self.readings(key, spelled).values()]
        if all(self.members(item) for _, parts in out for item, _ in parts):
            out += [("t", {(item, "")}) for item, _ in self.s.names.get(key, ()) if item in self.j.targets()
                    and self.s.substances[item]["class"] == "protein"]
        return out

    def members(self, item):
        """What an NCI group holds; nothing for a drug."""
        codes = self.s.ncit[item]["members"] & self.s.ncit.keys() if item in self.s.ncit else ()
        return {self.j.drug(unii) for code in codes for unii in self.s.by_ncit.get(code, {code})}


def uniprot_numbers(record):
    """FDA's UniProt numbers for a protein, without the isoform; a mistyped one is no number."""
    pattern = r"([OPQ]\d[A-Z\d]{3}\d|[A-NR-Z]\d(?:[A-Z][A-Z\d]{2}\d){1,2})(?:-\d+)?"
    return {found[1] for code in record["codes"].get("UNIPROT", ()) if (found := re.fullmatch(pattern, code.strip()))}


def fits(names, protein):
    """One of FDA's names lies in one of UniProt's, or holds the gene: GLP-1 receptor isn't glucagon."""
    def inside(short, long):
        return f" {spelling(short)} " in f" {spelling(long)} "
    return any(inside(name, own) for name in names for own in protein["names"]) or any(
        inside(gene, name) for name in names for gene in protein["genes"])


def text(sources, joins, names):
    """The table's three sections. The same files give the same text.

    1. A line for each substance: its number, name, drug, who joined them, the drug it was kept apart from,
       why, UniProt numbers, targets and members. A line's place is what the other columns and lines refer to.
    2. A line for each substance again: the names that mean it alone, by how a source says them.
    3. The other names: every reading as how a source says it, then the substances, with the list's own words.
    """
    proteins = json.loads(sources.path("uniprot").read_text(encoding="utf-8"))
    sources.dates["uniprot"] = proteins["date"]
    answers = {}
    for key in names.keys():
        answers[key] = names.rows(key)
        for words, uniis in names.spellings(key).items():
            answers[words] = names.rows(key, uniis) or answers[key]
    known = sources.substances
    used, waiting = set(), {item for rows in answers.values() for _, parts in rows for item, _ in parts if item}
    while waiting:
        used |= waiting
        found = {joins.drug(item) for item in waiting}
        for item in waiting:
            found |= names.members(item) | {target for target, _ in sources.actions.get(item, ())}
            found |= {joins.apart[item][0]} if item in joins.apart else set()
        waiting = {item for item in found if item in known or item in sources.ncit} - used

    def shown(item):
        return (known.get(item) or sources.ncit[item])["name"]

    order = sorted(used, key=lambda item: (norm(shown(item)), item))
    place = {item: str(number) for number, item in enumerate(order)}
    lines, alone, others = [], collections.defaultdict(lambda: collections.defaultdict(list)), []
    for item in order:
        drug, by = joins.memo[item] if joins.drug(item) != item else ("", "")
        apart, why = joins.apart.get(item, ("", ""))
        record = known.get(item, {"codes": {}, "all_names": ()})
        numbers = sorted(n for n in uniprot_numbers(record)
                         if n in proteins["proteins"] and fits(record["all_names"], proteins["proteins"][n]))
        actions = sorted((int(place[target]), action) for target, action in sources.actions.get(item, ()) if target in place)
        lines.append("\t".join((item, shown(item), place.get(drug, ""), by, place.get(apart, ""), why, ",".join(numbers),
                                "|".join(f"{target} {action}" for target, action in actions),
                                ",".join(sorted(map(place.get, names.members(item)), key=int)))).rstrip("\t"))
    for key, rows in sorted(answers.items()):
        cells = sorted(how + " " + "|".join(sorted(place.get(item, "") + ("=" + words if words else "")
                                                   for item, words in parts)) for how, parts in rows)
        if len(cells) == 1 and re.fullmatch(r"\S+ \d+", cells[0]) and " " not in key:
            how, number = cells[0].split(" ")
            alone[int(number)][how].append(key)
        elif cells:
            others.append("\t".join([key, *cells]))
    named = ["\t".join(" ".join([how, *keys]) for how, keys in sorted(alone[number].items())) for number in range(len(order))]
    return "\n\f\n".join("\n".join(section) for section in (lines, named, others))


def read(table):
    """What changes are counted in: the drugs, the joins, and the names with their readings."""
    substances, alone, others = (part.split("\n") for part in table.split("\n\f\n"))
    rows = [line.split("\t") + [""] * 8 for line in substances]
    names = {key: [f"{how} {row[0]}"] for row, line in zip(rows, alone) for cell in line.split("\t")
             for how, *keys in [cell.split(" ")] for key in keys}

    def named(cell):
        how, _, parts = cell.partition(" ")
        items = [part.partition("=") for part in parts.split("|")]
        return how + " " + "|".join(sorted((rows[int(item)][0] if item else "") + mark + words for item, mark, words in items))

    names |= {row[0]: sorted(map(named, row[1:])) for row in (line.split("\t") for line in others)}
    return {"drugs": {row[0]: row[1] for row in rows if not row[2]},
            "joins": {f"{row[1]} -> {rows[int(row[2])][1]}": row[3] for row in rows if row[2]},
            "names": names}


def changes(old, new):
    for kind in ("drugs", "joins", "names"):
        before, after = old[kind], new[kind]
        for word, found in (("added", after.keys() - before.keys()), ("gone", before.keys() - after.keys()),
                            ("changed", {k for k in before.keys() & after.keys() if before[k] != after[k]})):
            shown = [f"{k} ({(before | after)[k]})" if kind == "drugs" else k for k in sorted(found)]
            yield f"{kind} {word}: {len(found)}" + ("  " + "; ".join(shown[:20]) if shown else "")


def download(folder):
    def fetch(url):
        return urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": "biomcp-drug-table"}), timeout=600)

    folder.mkdir(parents=True, exist_ok=True)
    for source, (name, url) in FILES.items():
        if source != "uniprot":
            with fetch(url) as reply, open(folder / name, "wb") as file:
                shutil.copyfileobj(reply, file)
    numbers = set()
    for record in json.load(one_file(folder / FILES["substances"][0]))["results"]:
        codes = [code["code"] for code in record.get("codes", []) if code.get("code_system") == "UNIPROT"]
        numbers |= uniprot_numbers({"codes": {"UNIPROT": codes}})
    proteins, numbers = {}, sorted(numbers)
    for start in range(0, len(numbers), 100):
        query = {"accessions": ",".join(numbers[start:start + 100]), "fields": "accession,protein_name,gene_names", "size": 100}
        with fetch(FILES["uniprot"][1] + urllib.parse.urlencode(query)) as reply:
            for entry in json.load(reply)["results"]:
                names = re.findall(r'"(?:fullName|shortNames)": (?:\[)?\{[^}]*?"value": "([^"]+)"', json.dumps(entry))
                genes = [gene["value"] for group in entry.get("genes", []) for gene in
                         [group.get("geneName"), *group.get("synonyms", [])] if gene]
                proteins[entry["primaryAccession"]] = {"names": names, "genes": genes}
    found = {"date": datetime.date.today().isoformat(), "proteins": proteins}
    (folder / FILES["uniprot"][0]).write_text(json.dumps(found, sort_keys=True), encoding="utf-8")


def build(folder, output):
    sources = Sources(folder)
    joins = Joins(sources)
    new = text(sources, joins, Names(sources, joins))
    old = one_file(output).read().decode() if output.exists() else ""
    if new != old:
        print("\n".join(changes(read(old), read(new))) if old else "first table")
        with zipfile.ZipFile(output, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as archive:
            archive.writestr(zipfile.ZipInfo("table.tsv"), new, zipfile.ZIP_DEFLATED, 9)
    dates = ["\t".join((source, sources.dates[source], CREDITS[source])) + "\n" for source in FILES]
    output.with_name("sources.tsv").write_text("".join(dates), encoding="utf-8")
    counts = {kind: len(found) for kind, found in read(new).items()}
    print(f"{counts}, {output.stat().st_size:,} bytes")


def shipped_sources():
    """The files behind the shipped table: {source: (date, credit)}."""
    lines = TABLE.with_name("sources.tsv").read_text(encoding="utf-8").splitlines()
    return {source: (date, credit) for source, date, credit in (line.split("\t") for line in lines)}


def check(today):
    """Every file behind the shipped table is at most two months old."""
    dates = {source: date for source, (date, _) in shipped_sources().items()}
    old = [f"{source} is from {date}" for source, date in dates.items()
           if today - datetime.date.fromisoformat(date) > datetime.timedelta(days=OLDEST_DAYS)]
    if old or dates.keys() != FILES.keys():
        sys.exit("Rebuild the drug table with scripts/drug_table.py: " + ("; ".join(old) or "it lacks a source"))
    print("Every source of the drug table is at most two months old")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(dest="command", required=True)
    building = commands.add_parser("build")
    building.add_argument("folder", type=Path)
    building.add_argument("--download", action="store_true")
    building.add_argument("--output", type=Path, default=TABLE)
    checking = commands.add_parser("check")
    checking.add_argument("--today", type=datetime.date.fromisoformat, default=datetime.date.today())
    args = parser.parse_args()
    if args.command == "check":
        return check(args.today)
    if args.download:
        download(args.folder)
    build(args.folder, args.output)


if __name__ == "__main__":
    main()
