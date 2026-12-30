"""Writes tests/fixtures/exact_numbers.tsv: the f64 bits of exact fractions and of two constants.

Usage: python3 -I tools/oracle/exact_numbers.py > tests/fixtures/exact_numbers.tsv

Columns (tab): id, kind (fraction or constant), numerator, denominator, the 16 hexadecimal digits
of the f64. A constant has `-` for numerator and denominator.
The fractions are made with `fractions.Fraction` (float of a Fraction is correctly rounded).
The two constants are computed with 100 digits (`decimal`; mpmath is not installed) from the exact
values of spec/constants.tsv.
"""
import struct
from decimal import Context, Decimal, setcontext
from fractions import Fraction

FRACTIONS = [
    (1, 3), (2, 3), (-1, 5), (1, 10), (4, 405), (743, 336), (46, 25515),
    (9007199254740992, 1), (1, 9007199254740992), (9007199254740991, 9007199254740992),
    (9007199254740991, 3), (123456789012345, 987654321098765),
    (6004799503160661, 1125899906842624), (-4503599627370497, 9007199254740991),
]


def bits(x):
    return struct.pack(">d", x).hex()


def pi_digits():
    """pi with 100 digits (Machin: 16 atan(1/5) - 4 atan(1/239))."""
    setcontext(Context(prec=110))

    def atan_inv(n):
        x = Decimal(1) / n
        total, term, k = x, x, 1
        while abs(term) > Decimal(10) ** -105:
            term = -term * x * x
            k += 2
            total += term / k
        return total

    return 16 * atan_inv(5) - 4 * atan_inv(239)


def constants(path):
    values = {}
    with open(path, encoding="utf-8") as fh:
        for line in fh.read().splitlines()[1:]:
            cells = line.split("\t")
            values[cells[1]] = Decimal(cells[2])
    pi = pi_digits()
    h, c, k, au = (values[n] for n in ("planck_constant", "speed_of_light", "boltzmann_constant",
                                       "astronomical_unit"))
    stefan = 2 * pi ** 5 * k ** 4 / (15 * h ** 3 * c ** 2)
    parsec = Decimal(648000) / pi * au
    return {"stefan_boltzmann_constant": float(stefan), "parsec": float(parsec)}


def main():
    print("# Written by tools/oracle/exact_numbers.py. Do not edit.")
    print("# id\tkind\tnumerator\tdenominator\tf64 bits (hexadecimal)")
    for num, den in FRACTIONS:
        print(f"f_{num}_{den}\tfraction\t{num}\t{den}\t{bits(float(Fraction(num, den)))}")
    for name, value in constants("spec/constants.tsv").items():
        print(f"{name}\tconstant\t-\t-\t{bits(value)}")


main()
