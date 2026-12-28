<?php
$data = json_decode(file_get_contents('input'), true, 512, JSON_THROW_ON_ERROR);
$budget = 512 - $data[0];
$i = count($data);
while ($i > 1 && $data[$i - 1] <= $budget) {
    $budget -= $data[--$i];
}
$result = [$data[0], ...array_slice($data, $i)];
echo json_encode($result, JSON_THROW_ON_ERROR), PHP_EOL;
