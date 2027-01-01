"""Compare the structures that FDA publishes: whether one substance is a part of another.

A structure is a SMILES text. Two parts are the same molecule when their atoms, isotopes, links and
mirror forms agree and they hold the same hydrogens once charges are taken away.
"""

import collections
import functools
import hashlib
import itertools
import re

TOKEN = re.compile(r"(\[[^\]]+\]|Br|Cl|[BCNOPSFI]|[bcnops]|[-=#$:/\\.()~]|%\d\d|\d)")
ATOM = re.compile(r"\[(\d*)([A-Z][a-z]?|[a-z][a-z]?|\*)(@{0,2})(?:[A-Z]{2}\d+)?(H?)(\d*)((?:\+|-)*)(\d*)(?::\d+)?\]")
VALENCE = {"B": (3,), "C": (4,), "N": (3, 5), "O": (2,), "P": (3, 5), "S": (2, 4, 6)}
ORDER = {"=": 2, "#": 3, "$": 4}


class Molecule:
    """Atoms as [element, isotope, hydrogens less charge, turn], and each atom's neighbours in SMILES order."""

    def __init__(self, smiles):
        self.atoms, self.near, self.order = [], [], {}
        aromatic, bare, open_rings, branches, last, bond = set(), set(), {}, [], None, None
        tokens = TOKEN.findall(smiles)
        if "".join(tokens) != smiles:
            raise ValueError(smiles)
        for token in tokens:
            if token == "(":
                branches.append(last)
            elif token == ")":
                last = branches.pop()
            elif token == ".":
                last = bond = None
            elif token in "-=#$:/\\~":
                bond = token
            elif token[0] == "%" or token.isdigit():
                other = open_rings.pop(token, None)
                if other is None:
                    open_rings[token] = (last, len(self.near[last]), bond)
                    self.near[last].append(None)
                else:
                    self.near[other[0]][other[1]] = last
                    self.near[last].append(other[0])
                    self.order[frozenset((last, other[0]))] = ORDER.get(bond or other[2], 1)
                bond = None
            else:
                here = len(self.atoms)
                self.near.append([])
                if token[0] == "[":
                    isotope, element, turn, one, count, signs, size = ATOM.fullmatch(token).groups()
                    hydrogens = int(count or 1) if one else 0
                    charge = int(size or len(signs)) * (-1 if "-" in signs else 1) if signs else 0
                    atom = [element.capitalize(), isotope, hydrogens - charge, len(turn)]
                else:
                    atom = [token.capitalize(), "", 0, 0]
                    bare.add(here)
                if token.lstrip("[0123456789")[0].islower():
                    aromatic.add(here)
                self.atoms.append(atom)
                if last is not None:
                    self.near[last].append(here)
                    self.near[here].append(last)
                    self.order[frozenset((last, here))] = ORDER.get(bond, 1)
                if atom[3] and token[0] == "[" and hydrogens:
                    self.near[here].append("H")
                last, bond = here, None
        for atom in bare:
            used = sum(self.order[frozenset((atom, other))] for other in self.near[atom]) + (
                atom in aromatic and self.atoms[atom][0] in "CNPB")
            element = self.atoms[atom][0]
            room = next((valence for valence in VALENCE.get(element, (1,)) if valence >= used), used)
            self.atoms[atom][2] = 0 if atom in aromatic and element in "NP" else room - used
        self.fold()

    def fold(self):
        """A hydrogen written as an atom counts with the atom that holds it."""
        self.gone = {here for here, atom in enumerate(self.atoms) if atom[:2] == ["H", ""] and len(self.near[here]) == 1}
        for here in self.gone:
            holder, = self.near[here]
            if holder not in self.gone and holder != "H":
                self.atoms[holder][2] += 1 + self.atoms[here][2]
                self.near[holder][self.near[holder].index(here)] = "H"

    def links(self, atom, cut=()):
        return [n for n in self.near[atom] if n != "H" and frozenset((atom, n)) not in cut]

    def pieces(self, cut=()):
        """The molecule's separate parts."""
        left = set(range(len(self.atoms))) - self.gone
        while left:
            part, waiting = set(), [min(left)]
            while waiting:
                atom = waiting.pop()
                if atom not in part:
                    part.add(atom)
                    waiting += self.links(atom, cut)
            left -= part
            yield part

    def key(self, part, cut=(), mirror=True):
        """A text that is the same for the same molecule, however it is written down.
        A bond in cut is opened by water: its first atom gains OH, its second H."""
        gains = collections.Counter(bond for bond, _ in cut.values()) if cut else {}
        freed = {second for _, second in cut.values()} if cut else set()
        water = sum(gains[a] for a in part if a in gains) + len(freed & part)
        label = {a: f"{self.atoms[a][0]}{self.atoms[a][1]}" for a in part}
        nodes, near = set(part), {a: self.links(a, cut) for a in part}
        for atom in part & set(gains):
            for number in range(gains[atom]):
                label[atom, number], near[atom, number] = "O", [atom]
                near[atom] = near[atom] + [(atom, number)]
                nodes.add((atom, number))
        label = self.refine(label, near)
        for _ in range(3 if mirror else 0):  # a mirror centre may only show once others are told apart
            turned = {a: self.turn(a, label, cut) for a in part}
            label = self.refine({a: label[a] + turned.get(a, "") for a in nodes}, near)
        hydrogens = sum(self.atoms[a][2] for a in part) + water
        return digest("".join(sorted(label.values()))) + f":{len(nodes)}:{hydrogens}"

    @staticmethod
    def refine(label, near):
        kinds = 0
        while len(set(label.values())) > kinds:
            kinds = len(set(label.values()))
            label = {a: digest(label[a] + "(" + ",".join(sorted(label[n] for n in near[a])) + ")") for a in label}
        return label

    def turn(self, atom, label, cut):
        """Which way a mirror centre turns, seen from its neighbours' labels; "" where two are alike."""
        if not self.atoms[atom][3] or self.atoms[atom][0] == "N":
            return ""
        seen = [label.get(n, "") if frozenset((atom, n)) not in cut else "~" for n in self.near[atom]]
        if len(seen) not in (3, 4) or len(set(seen)) < len(seen):
            return ""
        swaps = sum(a > b for a, b in itertools.combinations(seen, 2))
        return "@" if (swaps + self.atoms[atom][3]) % 2 else "@@"

    def esters(self):
        """The links that water opens: an oxygen between a carbon and an acid's carbon, phosphorus, sulfur or boron."""
        for atom, (element, *_) in enumerate(self.atoms):
            if element not in ("C", "P", "S", "B") or atom in self.gone:
                continue
            links = self.links(atom)
            if element == "B" or any(self.order[frozenset((atom, n))] == 2 and self.atoms[n][0] == "O" for n in links):
                for oxygen in links:
                    if self.atoms[oxygen][0] == "O" and len(self.links(oxygen)) == 2:
                        yield frozenset((atom, oxygen)), (atom, oxygen)


def digest(text):
    return hashlib.blake2b(text.encode(), digest_size=8).hexdigest()


def size(key):
    return int(key.split(":")[1])


@functools.lru_cache(maxsize=None)
def parts(smiles, mirror=True):
    """The keys of a structure's separate parts; none where it can't be read."""
    try:
        molecule = Molecule(smiles)
        return frozenset(molecule.key(part, mirror=mirror) for part in molecule.pieces())
    except (ValueError, AttributeError, KeyError, IndexError, TypeError):
        return frozenset()


@functools.lru_cache(maxsize=None)
def freed_parts(smiles):
    """The keys, without mirror forms, of what water frees from a structure's esters."""
    if not parts(smiles):
        return frozenset()
    molecule, found = Molecule(smiles), set()
    bonds = dict(itertools.islice(molecule.esters(), 8))
    for count in range(1, len(bonds) + 1):
        for chosen in itertools.combinations(bonds, count):
            cut = {bond: bonds[bond] for bond in chosen}
            found |= {molecule.key(part, cut, mirror=False) for part in molecule.pieces(cut)}
    return frozenset(found) - parts(smiles, False)
