"""Build the table that decides which drug a name means (sdlc/initiatives/drug-names.md).

Usage: python3 scripts/drug_table.py build FOLDER [--download] [--output FILE]
       python3 scripts/drug_table.py check [--today YYYY-MM-DD]

build reads the publishers' files from FOLDER, writes the table that BioMCP ships and prints what
changed since the last one. FOLDER/drug-joins.tsv then holds the evidence for every join, kept or
refused. --download first fetches the files into FOLDER (about 500 MB).
check, which a release runs, stops when a file behind the table is older than two months.

drug_table_sources.py reads the files, drug_table_joins.py decides which substances are one drug,
drug_structures.py compares their structures, and what a name means is decided here. The program only
looks names up.
"""

import argparse
import collections
import datetime
import json
from pathlib import Path
import re
import sys
import zipfile

from drug_table_joins import Joins, evidence
from drug_table_sources import CREDITS, FILES, LISTS, Sources, download, norm, one_file, spelling, the, uniprot_numbers

TABLE = Path(__file__).resolve().parents[1] / "crates/biomcp-adapters/src/drug_table/table.zip"
OLDEST_DAYS = 62
RXNORM_PRODUCT = "P"
LONGER = "+"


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
        parent = the(self.s.rx_links.get((rxcui, "form_of"), ()))
        if unii := self.numbered(rxcui):
            # Infliximab-dyyb has infliximab's number in FDA's file.
            name = self.s.rx_name[rxcui]
            fda = self.s.substances[unii]["name"]
            more = unii == self.numbered(parent) if parent else set(spelling(fda).split()) < set(spelling(name).split())
            return {(unii, name if more and norm(name) != norm(fda) else "")}  # epoetin alfa is FDA's "epoetin"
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
        """The ingredients of a product list. Words that say more than the substance's name stay:
        insulin lispro protamine has insulin lispro's number."""
        def worded(name):
            for item, words in self.ingredient(name) or ():
                own = set(spelling((self.s.substances.get(item) or self.s.ncit[item])["name"]).split())
                official = any(i == item and kind == "o" for i, kind in self.s.names.get(norm(name), ()))
                more = own < set(spelling(name).split()) and not official
                yield item, words or (name if more else "")
        return {part for name in ingredients for part in set(worded(name)) or self.pieces(name) or {(None, name)}}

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
                # Nusinersen sodium and nusinersen: one publisher joins them, and the lists name either for one brand.
                if same := self.same(out, parts, self.j.nearly_one):
                    out[same][0].add(LISTS[source] + mark)
                else:
                    self.hear(out, parts, LISTS[source] + mark)
        return out

    def same(self, out, parts, alike):
        """The reading that differs from these parts only in drugs that are alike."""
        drugs = self.drugs(parts)
        return None if drugs in out else next((known for known in out if len(known) == len(drugs) and all(
            any(one == other or alike(one, other) for other in known) for one in drugs)), None)

    def hear(self, out, parts, how):
        said, forms = out.setdefault(self.drugs(parts), (set(), set()))
        said.add(how)
        forms |= parts

    def product(self, key):
        out = self.product_readings([(source, key) for source in LISTS])
        for contents in sorted(self.s.rx_brands.get(key, ()), key=sorted):
            parts = {part for c in contents for part in self.of_rxnorm(c)}
            if same := self.same(out, parts, self.j.related):
                out[same][0].add(RXNORM_PRODUCT)
            else:
                self.hear(out, parts, RXNORM_PRODUCT)
        return self.named(out)

    def named(self, out):
        """Contents the table can't name don't stand beside contents it can."""
        good = {drugs: heard for drugs, heard in out.items() if not any(d.startswith("=") for d in drugs)}
        return good or out

    def readings(self, key, official=()):
        """What the name means to every source, or, spelled as FDA's official name, what FDA says."""
        s, j = self.s, self.j
        known = official or self.official.get(key) or self.common.get(key, set())
        own = {u for u in known if j.is_drug(j.drug(u)) or j.is_drug(u)}
        kind, first = "o" if key in self.official else "c", official and own
        out = {} if kind == "o" and own else self.product(key)
        for unii in sorted(own):
            more = s.fuller.get((key, unii), "") if kind == "c" and j.drug(unii) == unii else ""
            self.hear(out, {(unii, more)}, kind)

        def add(parts, how):
            """A further source's reading, unless it is a relative of one that stands.
            One that confirms a drug keeps the form it calls by this name: abobotulinumtoxinA."""
            for drug in sorted({drug for item, _ in parts if j.is_drug(drug := j.drug(item))}):
                if frozenset([drug]) in out:
                    out[frozenset([drug])][0].add(how)
                    out[frozenset([drug])][1].update(part for part in parts if norm(part[1]) == key)
                elif not first and not any(drug in drugs or any(j.related(drug, d) for d in drugs) for drugs in out):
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

    def rows(self, key, official=()):
        """The readings as the table holds them: (how each source says it, the parts)."""
        # "!": FDA calls the brand a kit without naming its contents, and only EMA names any.
        out = [("".join(sorted(said)) + "!" * (said == {"E"} and key in self.s.kits), parts)
               for said, found in self.readings(key, official).values()
               for parts in [set({(item, norm(words)): (item, words) for item, words in sorted(found, key=str)}.values())]]
        if all(self.members(item) for _, parts in out for item, _ in parts):
            out += [("t", {(item, "")}) for item, _ in self.s.names.get(key, ()) if item in self.j.targets()
                    and self.s.substances[item]["class"] == "protein"]
        return out

    def members(self, item):
        """What an NCI group holds; nothing for a drug."""
        codes = self.s.ncit[item]["members"] & self.s.ncit.keys() if item in self.s.ncit else ()
        return {self.j.drug(unii) for code in codes for unii in self.s.by_ncit.get(code, {code})}


def fits(names, protein):
    """One of FDA's names lies in one of UniProt's, or holds the gene: GLP-1 receptor isn't glucagon."""
    def inside(short, long):
        return f" {spelling(short)} " in f" {spelling(long)} "
    return any(inside(name, own) for name in names for own in protein["names"]) or any(
        inside(gene, name) for name in names for gene in protein["genes"])


def text(sources, joins, names):
    """The table's three sections. The same files give the same text.

    1. A line for each substance: its number, name, drug, who joined them, the drug it was kept apart from,
       who linked the two, what speaks against one drug, UniProt numbers, targets and members. A line's place is what the other columns and lines refer to.
    2. A line for each substance again: the names that mean it alone, by how a source says them.
    3. The other names: every reading as how a source says it, then the substances, with the list's own words.
    """
    proteins = json.loads(sources.path("uniprot").read_text(encoding="utf-8"))
    sources.dates["uniprot"] = proteins["date"]
    answers = {}
    for key in names.keys():
        spelled = sources.official.get(key, {})
        answers[key] = names.rows(key, spelled.get(key, ()))
        # Phenyl butyrate isn't phenylbutyrate: an official name with spaces has a line where that matters.
        for words, uniis in spelled.items():
            if words != key and (own := names.rows(key, uniis)) != answers[key]:
                answers[words] = own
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
        apart, link, why = joins.apart.get(item, ("", "", ""))
        record = known.get(item, {"codes": {}, "all_names": ()})
        numbers = sorted(n for n in uniprot_numbers(record)
                         if n in proteins["proteins"] and fits(record["all_names"], proteins["proteins"][n]))
        actions = sorted((int(place[target]), action) for target, action in sources.actions.get(item, ()) if target in place)
        lines.append("\t".join((item, shown(item), place.get(drug, ""), by, place.get(apart, ""), link, why, ",".join(numbers),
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
    rows = [line.split("\t") + [""] * 9 for line in substances]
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


def build(folder, output):
    sources = Sources(folder)
    joins = Joins(sources)
    (folder / "drug-joins.tsv").write_text("\n".join(sorted(evidence(joins))) + "\n", encoding="utf-8")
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
