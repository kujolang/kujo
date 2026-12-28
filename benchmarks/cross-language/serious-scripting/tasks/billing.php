<?php
$data = json_decode(file_get_contents('input'), true, 512, JSON_THROW_ON_ERROR);
$rates = ['read' => 2, 'search' => 5, 'delete' => 7];
$result = 0;
foreach ($data as $call) {
    $result += $rates[$call['tool']] * $call['units'];
}
echo json_encode($result, JSON_THROW_ON_ERROR), PHP_EOL;
