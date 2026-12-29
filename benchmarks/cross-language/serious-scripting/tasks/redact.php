<?php
$data = file_get_contents('input');
$result = preg_replace('/user=u[0-9]+/', 'user=[hidden]', $data);
echo json_encode($result, JSON_THROW_ON_ERROR), PHP_EOL;
