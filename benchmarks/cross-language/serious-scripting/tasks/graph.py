import json
from collections import defaultdict, deque

with open("input", encoding="utf-8") as file:
    data = json.load(file)
adj = defaultdict(list)
for src, dest in data:
    adj[src].append(dest)
last = max(dest for _, dest in data)
queue = deque([0])
dist = {0: 0}
while queue:
    node = queue.popleft()
    if node == last:
        break
    for dest in adj[node]:
        if dest not in dist:
            dist[dest] = dist[node] + 1
            queue.append(dest)
result = dist[last]
print(json.dumps(result))
