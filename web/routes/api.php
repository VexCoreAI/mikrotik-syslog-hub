<?php

use App\Http\Controllers\InternalApiController;
use Illuminate\Support\Facades\Route;

Route::prefix('internal')->group(function () {
    Route::get('/config', [InternalApiController::class, 'config']);
    Route::post('/events', [InternalApiController::class, 'storeEvent']);
});
