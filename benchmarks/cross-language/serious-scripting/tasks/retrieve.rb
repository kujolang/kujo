require 'json'
data = JSON.parse(File.read('input'))

query = data['query']
scores = data['rows'].map do |row|
  dot = row.each_index.sum { |i| row[i] * query[i] }
  dot / Math.sqrt(row.sum { |x| x * x })
end
result = scores.each_index.sort_by { |i| [-scores[i], i] }.first(10)
puts JSON.generate(result)
