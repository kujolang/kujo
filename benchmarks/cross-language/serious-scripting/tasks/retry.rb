require 'json'
data = JSON.parse(File.read('input'))

last = {}
data.each { |e| last[e['run']] = e['status'] }
result = last.select { |_, s| s == 429 || s == 503 }.keys.sort
puts JSON.generate(result)
