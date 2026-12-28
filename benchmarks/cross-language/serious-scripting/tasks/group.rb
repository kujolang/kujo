require 'json'
data = JSON.parse(File.read('input'))

result = Hash.new(0)
data.each { |r| result[r['team']] += r['cost'] }
puts JSON.generate(result)
