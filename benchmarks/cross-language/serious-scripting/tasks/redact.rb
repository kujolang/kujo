require 'json'
data = File.read('input', encoding: 'UTF-8')

result = data.gsub(/user=u[0-9]+/, 'user=[hidden]')
puts JSON.generate(result)
