require 'json'
data = JSON.parse(File.read('input'))

rates = {'read' => 2, 'search' => 5, 'delete' => 7}
result = data.sum { |c| rates[c['tool']] * c['units'] }
puts JSON.generate(result)
