<?php
$data = file_get_contents('input');
$result = base64_encode($data);
echo json_encode($result, JSON_THROW_ON_ERROR), PHP_EOL;
