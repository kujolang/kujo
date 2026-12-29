require 'json'
data = JSON.parse(File.read('input'))

result = data.sort
puts JSON.generate(result)
