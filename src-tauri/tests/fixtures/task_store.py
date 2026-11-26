"""Small dependency-free task store used by the runtime acceptance fixture."""
import json
from pathlib import Path


class TaskStore:
    def __init__(self, path):
        self.path = Path(path)
        self.tasks = json.loads(self.path.read_text()) if self.path.exists() else {}

    def add(self, name):
        if not isinstance(name, str) or not name.strip() or name in self.tasks:
            raise ValueError("Expected a unique nonempty task")
        self.tasks[name] = False

    def complete(self, name):
        if name not in self.tasks:
            raise KeyError(name)
        self.tasks[name] = True

    def save(self):
        self.path.write_text(json.dumps(self.tasks))
