require 'json'
require 'csv'

result = CSV.foreach('input').sum { |row| Integer(row[2]) }
puts JSON.generate(result)
