<?php
$data = json_decode(file_get_contents('input'), true, 512, JSON_THROW_ON_ERROR);
$result = [];
foreach ($data as $row) {
    $key = $row['team'];
    $result[$key] = ($result[$key] ?? 0) + $row['cost'];
}
$result = (object) $result;
echo json_encode($result, JSON_THROW_ON_ERROR), PHP_EOL;
