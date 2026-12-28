require 'json'
data = JSON.parse(File.read('input'))

counts = Hash.new(0)
result = 0
data.each do |n|
  result += counts[999 - n]
  counts[n] += 1
end
puts JSON.generate(result)
