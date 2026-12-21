import unittest
from verify import canonical, reference
from measure import stats
from paired import selected_workloads
from variants import sources
from render import clock
from runner import compare


class Tests(unittest.TestCase):
    def test_selected_controls_repeat_each_call_and_reject_typos(self):
        src = "\n".join(selected_workloads(["pass_99", "check_counter"], 3))
        self.assertEqual(src.splitlines().count("pass_99()"), 3)
        self.assertEqual(src.splitlines().count("check_counter()"), 3)
        self.assertIn("func ident(", src)
        self.assertNotIn("func owned_99(", src)
        with self.assertRaises(ValueError):
            list(selected_workloads(["absent"], 3))

    def test_fixture(self):
        graph = canonical()
        trace, route = reference(graph, 5, 93)
        self.assertEqual(len(set(v for v, _ in trace)), 97)
        self.assertTrue(all(b in graph[a] for a, b in zip(route, route[1:])))
        self.assertEqual(reference([[], []], 0, 1), ([[0, 0]], []))
        self.assertEqual(reference([[]], 0, 0), ([[0, 0]], [0]))

    def test_variant_inputs(self):
        variants = dict(sources(canonical(), 250000, warm=1000))
        self.assertEqual(len(set(variants.values())), 7)
        for src in variants.values():
            self.assertTrue(
                src.endswith(
                    "batch(graph, blank, 5, 93, 1000)\nbatch(graph, blank, 5, 93, 250000)\n"
                )
            )
        self.assertIn("u * 4", variants["padded"])
        self.assertIn("offset[u + 1]", variants["offsets"])

    def test_clock(self):
        for times in [
            [60, 0.1, 0.07],
            [0.1, 0.1, 0.1],
            [0.01, 2, 100],
            [1, None, 0.5],
            [0.01, 0.011, 0.012],
        ]:
            actual = [clock(times, i / 30)[0] for i in range(420)]
            self.assertEqual(actual, sorted(actual))
            self.assertEqual(actual[0], 0)
            self.assertEqual(actual[-61], max(filter(None, times)))
            self.assertEqual(
                actual, [clock(list(reversed(times)), i / 30)[0] for i in range(420)]
            )

    def test_dynamic_versions_are_not_pooled(self):
        old = dict(
            warm=1000,
            count=250000,
            implementations={
                key: dict(median_ns=100) for key in ("vm-fixed", "vm-dynamic")
            },
        )
        new = dict(old, dynamic_revision=2)
        self.assertEqual(list(compare(old, new)), ["vm-fixed"])
        self.assertEqual(len(compare(new, new)), 2)

    def test_summary(self):
        rows = [
            dict(ns=t, identity=dict(count=100, binary_sha256="test"))
            for t in [20, 10, 200]
        ]
        metrics = stats(rows)
        self.assertEqual(metrics["median_ns"], 20)
        self.assertEqual(metrics["mad_ns"], 10)

        def report(n):
            return dict(
                warm=1000, count=250000, implementations={"vm": dict(median_ns=n)}
            )

        self.assertEqual(compare(report(20), report(10))["vm"]["reduction_percent"], 50)
        self.assertTrue(compare(report(20), report(21))["vm"]["investigate"])


if __name__ == "__main__":
    unittest.main()
