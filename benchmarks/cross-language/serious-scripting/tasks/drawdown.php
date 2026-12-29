<?php
$data = json_decode(file_get_contents('input'), true, 512, JSON_THROW_ON_ERROR);
$peak = $data[0];
$result = 0;
foreach ($data as $price) {
    $peak = max($price, $peak);
    $result = max($result, $peak - $price);
}
echo json_encode($result, JSON_THROW_ON_ERROR), PHP_EOL;
