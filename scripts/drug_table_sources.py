"""Read the publishers' files behind the drug table; scripts/drug_table.py decides what they mean."""

import collections
import datetime
import io
import json
import re
import shutil
import urllib.parse
import urllib.request
import zipfile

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


def results(path, meta):
    """openFDA's records one by one, as the substances file holds 2.6 GB; meta takes the file's head."""
    file, decoder, text, place = io.TextIOWrapper(one_file(path), "utf-8"), json.JSONDecoder(), "", 0
    while '"results"' not in text:
        text += file.read(1 << 16)
    meta.update(last_updated=re.search(r'"last_updated": *"([^"]+)"', text)[1])
    place = text.index("[", text.index('"results"')) + 1
    while True:
        place = re.compile(r"[\s,]*").match(text, place).end()
        try:
            record, place = decoder.raw_decode(text, place)
        except json.JSONDecodeError:
            if text[place:place + 1] == "]":
                return
            more = file.read(1 << 20)
            if not more:
                raise
            text, place = text[place:] + more, 0
            continue
        yield record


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
        meta = {}
        yield from results(self.path(source), meta)
        self.dates[source] = meta["last_updated"]

    def read_substances(self):
        self.substances, self.names = {}, collections.defaultdict(set)
        self.by_ncit = collections.defaultdict(set)
        self.by_rxcui = collections.defaultdict(set)
        self.official = collections.defaultdict(lambda: collections.defaultdict(set))
        self.actions, self.fuller = collections.defaultdict(set), {}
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
                "all_names": {clean(n["name"]) for n in names}, "smiles": smiles,
                "mirror": (record.get("structure") or {}).get("stereochemistry"),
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
                    if kind == "c" and set(spelling(shown).split()) < set(spelling(clean(n["name"])).split()):
                        self.fuller[key, unii] = clean(n["name"])  # amphotericin B liposome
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


def uniprot_numbers(record):
    """FDA's UniProt numbers for a protein, without the isoform; a mistyped one is no number."""
    pattern = r"([OPQ]\d[A-Z\d]{3}\d|[A-NR-Z]\d(?:[A-Z][A-Z\d]{2}\d){1,2})(?:-\d+)?"
    return {found[1] for code in record["codes"].get("UNIPROT", ()) if (found := re.fullmatch(pattern, code.strip()))}


def download(folder):
    def fetch(url):
        return urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": "biomcp-drug-table"}), timeout=600)

    folder.mkdir(parents=True, exist_ok=True)
    for source, (name, url) in FILES.items():
        if source != "uniprot":
            with fetch(url) as reply, open(folder / name, "wb") as file:
                shutil.copyfileobj(reply, file)
    numbers = set()
    for record in results(folder / FILES["substances"][0], {}):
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
