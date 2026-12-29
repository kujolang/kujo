require 'json'
data = File.read('input', encoding: 'UTF-8')

words = data.split
result = (0...words.size).step(48).map { |i| words[i, 64].join(' ') }
puts JSON.generate(result)
