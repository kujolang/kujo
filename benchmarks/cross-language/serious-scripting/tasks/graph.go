package main

import (
	"encoding/json"
	"os"
)

func main() {
	raw, err := os.ReadFile("input")
	if err != nil {
		panic(err)
	}
	var data [][2]int
	if err := json.Unmarshal(raw, &data); err != nil {
		panic(err)
	}
	adj := map[int][]int{}
	last := 0
	for _, e := range data {
		adj[e[0]] = append(adj[e[0]], e[1])
		last = max(last, e[0], e[1])
	}
	queue := []int{0}
	dist := map[int]int{0: 0}
	for len(queue) > 0 {
		n := queue[0]
		queue = queue[1:]
		if n == last {
			break
		}
		for _, dest := range adj[n] {
			if _, ok := dist[dest]; !ok {
				dist[dest] = dist[n] + 1
				queue = append(queue, dest)
			}
		}
	}
	result := dist[last]
	if err := json.NewEncoder(os.Stdout).Encode(result); err != nil {
		panic(err)
	}
}
