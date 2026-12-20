<?php

return [
    'name' => env('APP_NAME', 'MikroTik Syslog Hub'),
    'env' => env('APP_ENV', 'production'),
    'debug' => (bool) env('APP_DEBUG', false),
    'url' => env('APP_URL', 'http://localhost:8000'),
    'timezone' => env('APP_TIMEZONE', 'UTC'),
    'locale' => 'en',
    'fallback_locale' => 'en',
    'key' => env('APP_KEY'),
    'cipher' => 'AES-256-CBC',
    'ingest_token' => env('INGEST_TOKEN', 'changeme-ingest-token'),
];
