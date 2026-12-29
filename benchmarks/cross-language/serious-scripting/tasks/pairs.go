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
	var data []int
	if err := json.Unmarshal(raw, &data); err != nil {
		panic(err)
	}
	counts := map[int]int{}
	result := 0
	for _, n := range data {
		result += counts[999-n]
		counts[n]++
	}
	if err := json.NewEncoder(os.Stdout).Encode(result); err != nil {
		panic(err)
	}
}
