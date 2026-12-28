<?php
$data = json_decode(file_get_contents('input'), false, 512, JSON_THROW_ON_ERROR);
function valid($sample, $schema) {
    if (!is_object($sample)) return false;
    foreach ($schema->required as $key) {
        if (!property_exists($sample, $key)) return false;
    }
    foreach ($schema->properties as $key => $rule) {
        if (!property_exists($sample, $key)) continue;
        $value = $sample->$key;
        if (isset($rule->enum) && !in_array($value, $rule->enum, true)) return false;
        if (($rule->type ?? null) === 'integer'
            && (!is_int($value) || $value < $rule->minimum)) return false;
    }
    return true;
}
$result = [];
foreach ($data->samples as $i => $sample) {
    if (valid($sample, $data->schema)) $result[] = $i;
}
echo json_encode($result, JSON_THROW_ON_ERROR), PHP_EOL;
