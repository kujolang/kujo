require 'json'
data = File.read('input', encoding: 'UTF-8')

result = data.scan(/user=u[0-9]+/)
puts JSON.generate(result)
