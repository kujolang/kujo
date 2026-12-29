<?php
$data = json_decode(file_get_contents('input'), true, 512, JSON_THROW_ON_ERROR);
$result = array_values(array_unique($data));
echo json_encode($result, JSON_THROW_ON_ERROR), PHP_EOL;
