<?php
$data = json_decode(file_get_contents('input'), true, 512, JSON_THROW_ON_ERROR);
$result = [];
foreach ($data as $call) {
    if (in_array($call['tool'], ['read', 'search'], true) && $call['units'] <= 500) {
        $result[] = $call['id'];
    }
}
echo json_encode($result, JSON_THROW_ON_ERROR), PHP_EOL;
