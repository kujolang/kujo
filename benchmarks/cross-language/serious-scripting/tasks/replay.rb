require 'json'
data = JSON.parse(File.read('input'))

result = data['keys'].map { |key| data['tape'].fetch(key, -1) }
puts JSON.generate(result)
