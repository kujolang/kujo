require 'json'
data = JSON.parse(File.read('input'))

result = data.uniq
puts JSON.generate(result)
