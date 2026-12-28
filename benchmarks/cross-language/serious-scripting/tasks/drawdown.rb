require 'json'
data = JSON.parse(File.read('input'))

peak = data.first
result = 0
data.each do |price|
  peak = price if price > peak
  result = [result, peak - price].max
end
puts JSON.generate(result)
