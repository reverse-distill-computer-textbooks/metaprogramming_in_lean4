"""Model the macro's single binding using an ordinary callable."""
from collections.abc import Callable
import unittest


def twice_once(produce: Callable[[], int]) -> int:
    held = produce()
    return held + held


def demo() -> int:
    held = 4
    return twice_once(lambda: twice_once(lambda: held + 1))


class BindingTest(unittest.TestCase):
    def test_signed_values(self):
        for n in range(-128, 129):
            self.assertEqual(twice_once(lambda: n), 2 * n)

    def test_binding_count_and_nested_scope(self):
        held = 4
        seen = []
        def compute() -> int:
            seen.append(held)
            return held + 1
        self.assertEqual(twice_once(lambda: twice_once(compute)), 20)
        self.assertEqual(seen, [4])


if __name__ == "__main__":
    print(demo())
