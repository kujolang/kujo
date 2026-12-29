"""Exact, stable NumPy search over the same persisted JSON shards."""
import numpy as np
from main import run


def normalize(v):
    a = np.asarray(v, dtype=float)
    return (a / np.linalg.norm(a)).tolist()


def top(query, rows, k):
    q = normalize(query)
    matrix = np.asarray([row["v"] for row in rows])
    scores = (matrix @ q) / np.linalg.norm(matrix, axis=1)
    return np.argsort(-scores, kind="stable")[:k], scores


run(normalize, top)
