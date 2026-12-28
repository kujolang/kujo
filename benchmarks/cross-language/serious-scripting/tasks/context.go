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
	budget := 512 - data[0]
	i := len(data)
	for i > 1 && data[i-1] <= budget {
		i--
		budget -= data[i]
	}
	result := append([]int{data[0]}, data[i:]...)
	if err := json.NewEncoder(os.Stdout).Encode(result); err != nil {
		panic(err)
	}
}
