"""Continuum calculator acceptance assertions, independent of model tests."""
import unittest

import calculator


class CalculatorAcceptance(unittest.TestCase):
    def test_addition(self):
        self.assertEqual(calculator.add(9, 4), 13)

    def test_subtraction(self):
        self.assertEqual(calculator.subtract(9, 4), 5)

    def test_multiplication(self):
        self.assertEqual(calculator.multiply(9, 4), 36)

    def test_division(self):
        self.assertEqual(calculator.divide(5, 2), 2.5)

    def test_negative_numbers(self):
        self.assertEqual(calculator.add(-7, 2), -5)

    def test_zero_values(self):
        self.assertEqual(calculator.multiply(9, 0), 0)

    def test_division_by_zero(self):
        with self.assertRaises(ZeroDivisionError):
            calculator.divide(2, 0)

    def test_invalid_input(self):
        with self.assertRaises(TypeError):
            calculator.add("5", 2)
