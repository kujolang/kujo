package main

import (
	"encoding/json"
	"math"
	"os"
	"sort"
)

func main() {
	raw, err := os.ReadFile("input")
	if err != nil {
		panic(err)
	}
	var data struct {
		Query []int
		Rows  [][]int
	}
	if err := json.Unmarshal(raw, &data); err != nil {
		panic(err)
	}
	indices := make([]int, len(data.Rows))
	scores := make([]float64, len(data.Rows))
	for i, row := range data.Rows {
		dot, norm := 0, 0
		for j, x := range row {
			dot += data.Query[j] * x
			norm += x * x
		}
		indices[i] = i
		scores[i] = float64(dot) / math.Sqrt(float64(norm))
	}
	sort.SliceStable(indices, func(i, j int) bool { return scores[indices[i]] > scores[indices[j]] })
	result := indices[:min(10, len(indices))]
	if err := json.NewEncoder(os.Stdout).Encode(result); err != nil {
		panic(err)
	}
}
