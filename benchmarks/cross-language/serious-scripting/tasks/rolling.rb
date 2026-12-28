require 'json'
data = JSON.parse(File.read('input'))

total = 0
result = []
data.each_with_index do |n, i|
  total += n
  total -= data[i - 16] if i >= 16
  result << total if i >= 15
end
puts JSON.generate(result)
