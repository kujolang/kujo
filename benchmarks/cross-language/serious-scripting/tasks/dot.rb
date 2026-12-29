require 'json'
data = JSON.parse(File.read('input'))

query = data['query']
result = data['rows'].map do |row|
  row.each_index.sum { |i| row[i] * query[i] }
end
puts JSON.generate(result)
