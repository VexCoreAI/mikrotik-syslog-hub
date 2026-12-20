<?php

use App\Http\Controllers\DashboardController;
use App\Http\Controllers\RouterController;
use App\Http\Controllers\SettingsController;
use Illuminate\Support\Facades\Route;

Route::get('/', [DashboardController::class, 'index'])->name('dashboard');
Route::get('/feed', [DashboardController::class, 'feed'])->name('dashboard.feed');

Route::get('/routers', [RouterController::class, 'index'])->name('routers.index');
Route::post('/routers', [RouterController::class, 'store'])->name('routers.store');
Route::put('/routers/{router}', [RouterController::class, 'update'])->name('routers.update');
Route::delete('/routers/{router}', [RouterController::class, 'destroy'])->name('routers.destroy');

Route::get('/settings', [SettingsController::class, 'index'])->name('settings.index');
Route::post('/settings', [SettingsController::class, 'update'])->name('settings.update');
Route::post('/settings/test-waha', [SettingsController::class, 'testWaha'])->name('settings.test_waha');
