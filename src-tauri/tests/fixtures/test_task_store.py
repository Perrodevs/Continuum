from pathlib import Path
import tempfile
import unittest

from task_store import TaskStore


class TaskAcceptance(unittest.TestCase):
    def setUp(self):
        temp = self.enterContext(tempfile.TemporaryDirectory())
        self.path = Path(temp) / "tasks.json"
        self.store = TaskStore(self.path)

    def test_empty(self):
        self.assertEqual(self.store.tasks, {})

    def test_add_and_complete(self):
        self.store.add("notes")
        self.assertEqual(self.store.tasks, {"notes": False})
        self.store.complete("notes")
        self.assertEqual(self.store.tasks, {"notes": True})

    def test_invalid(self):
        for name in ("", " ", None, 2):
            with self.subTest(name=name), self.assertRaises(ValueError):
                self.store.add(name)

    def test_duplicate_and_missing(self):
        self.store.add("notes")
        with self.assertRaises(ValueError):
            self.store.add("notes")
        with self.assertRaises(KeyError):
            self.store.complete("missing")

    def test_reopen(self):
        self.store.add("notes")
        self.store.complete("notes")
        self.store.save()
        self.assertEqual(TaskStore(self.path).tasks, {"notes": True})
