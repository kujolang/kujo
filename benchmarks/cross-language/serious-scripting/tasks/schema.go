package main

import (
	"encoding/json"
	"math"
	"os"
	"slices"
)

type Schema struct {
	Required   []string
	Properties map[string]struct {
		Enum    []any
		Type    string
		Minimum float64
	}
}

func valid(schema Schema, sample any) bool {
	row, ok := sample.(map[string]any)
	if !ok {
		return false
	}
	for _, key := range schema.Required {
		if _, ok := row[key]; !ok {
			return false
		}
	}
	for key, rule := range schema.Properties {
		v, ok := row[key]
		if !ok {
			continue
		}
		if rule.Enum != nil && !slices.Contains(rule.Enum, v) {
			return false
		}
		if rule.Type == "integer" {
			n, ok := v.(float64)
			if !ok || math.Trunc(n) != n || n < rule.Minimum {
				return false
			}
		}
	}
	return true
}

func main() {
	raw, err := os.ReadFile("input")
	if err != nil {
		panic(err)
	}
	var data struct {
		Schema  Schema
		Samples []any
	}
	if err := json.Unmarshal(raw, &data); err != nil {
		panic(err)
	}
	result := []int{}
	for i, sample := range data.Samples {
		if valid(data.Schema, sample) {
			result = append(result, i)
		}
	}
	if err := json.NewEncoder(os.Stdout).Encode(result); err != nil {
		panic(err)
	}
}
