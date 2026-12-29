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
	var data struct {
		Query []int
		Rows  [][]int
	}
	if err := json.Unmarshal(raw, &data); err != nil {
		panic(err)
	}
	result := make([]int, len(data.Rows))
	for i, row := range data.Rows {
		for j, x := range row {
			result[i] += data.Query[j] * x
		}
	}
	if err := json.NewEncoder(os.Stdout).Encode(result); err != nil {
		panic(err)
	}
}
