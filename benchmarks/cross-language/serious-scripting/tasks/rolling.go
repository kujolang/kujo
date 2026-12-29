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
	result := []int{}
	total := 0
	for i, n := range data {
		total += n
		if i >= 16 {
			total -= data[i-16]
		}
		if i >= 15 {
			result = append(result, total)
		}
	}
	if err := json.NewEncoder(os.Stdout).Encode(result); err != nil {
		panic(err)
	}
}
