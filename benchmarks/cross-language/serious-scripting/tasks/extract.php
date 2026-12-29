<?php
$data = file_get_contents('input');
preg_match_all('/user=u[0-9]+/', $data, $matches);
$result = $matches[0];
echo json_encode($result, JSON_THROW_ON_ERROR), PHP_EOL;
