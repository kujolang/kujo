require 'json'

result = []
File.foreach('input') do |line|
  row = JSON.parse(line)
  result << row['id'] if row['cost'] >= 750
end
puts JSON.generate(result)
