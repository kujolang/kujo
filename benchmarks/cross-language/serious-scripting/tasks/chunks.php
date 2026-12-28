<?php
$data = file_get_contents('input');
$words = explode(' ', $data);
$result = [];
for ($i = 0; $i < count($words); $i += 48) {
    $result[] = implode(' ', array_slice($words, $i, 64));
}
echo json_encode($result, JSON_THROW_ON_ERROR), PHP_EOL;
