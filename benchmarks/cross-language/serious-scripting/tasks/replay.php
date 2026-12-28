<?php
$data = json_decode(file_get_contents('input'), true, 512, JSON_THROW_ON_ERROR);
$result = [];
foreach ($data['keys'] as $key) {
    $result[] = $data['tape'][$key] ?? -1;
}
echo json_encode($result, JSON_THROW_ON_ERROR), PHP_EOL;
