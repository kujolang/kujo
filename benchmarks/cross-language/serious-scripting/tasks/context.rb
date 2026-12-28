require 'json'
data = JSON.parse(File.read('input'))

budget = 512 - data.first
i = data.length
while i > 1 && data[i - 1] <= budget
  i -= 1
  budget -= data[i]
end
result = [data.first] + data.drop(i)
puts JSON.generate(result)
