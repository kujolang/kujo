require 'json'
data = JSON.parse(File.read('input'))

schema = data['schema']
samples = data['samples']
result = samples.each_index.select do |i|
  row = samples[i]
  next false unless row.is_a?(Hash) && schema['required'].all? { |k| row.key?(k) }
  schema['properties'].all? do |key, rule|
    next true unless row.key?(key)
    v = row[key]
    next false if rule['enum'] && !rule['enum'].include?(v)
    rule['type'] != 'integer' || (v.is_a?(Integer) && v >= rule['minimum'])
  end
end
puts JSON.generate(result)
