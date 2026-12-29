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
	var data []struct {
		Team string
		Cost int
	}
	if err := json.Unmarshal(raw, &data); err != nil {
		panic(err)
	}
	result := map[string]int{}
	for _, row := range data {
		result[row.Team] += row.Cost
	}
	if err := json.NewEncoder(os.Stdout).Encode(result); err != nil {
		panic(err)
	}
}
