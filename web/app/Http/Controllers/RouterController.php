<?php

namespace App\Http\Controllers;

use App\Models\Router;
use Illuminate\Http\Request;

class RouterController extends Controller
{
    public function index()
    {
        $routers = Router::orderBy('name')->get();

        return view('routers', compact('routers'));
    }

    public function store(Request $request)
    {
        $data = $request->validate([
            'ip_address' => ['required', 'ip', 'unique:routers,ip_address'],
            'name' => ['required', 'string', 'max:120'],
            'zabbix_host' => ['nullable', 'string', 'max:120'],
            'notes' => ['nullable', 'string', 'max:500'],
        ]);
        $data['is_active'] = $request->boolean('is_active', true);

        Router::create($data);

        return redirect()->route('routers.index')->with('status', 'Router added. Ingestor syncs within 15s.');
    }

    public function update(Request $request, Router $router)
    {
        $data = $request->validate([
            'name' => ['required', 'string', 'max:120'],
            'zabbix_host' => ['nullable', 'string', 'max:120'],
            'notes' => ['nullable', 'string', 'max:500'],
        ]);
        $data['is_active'] = $request->boolean('is_active');

        $router->update($data);

        return redirect()->route('routers.index')->with('status', "Updated {$router->name}.");
    }

    public function destroy(Router $router)
    {
        $router->delete();

        return redirect()->route('routers.index')->with('status', 'Router removed.');
    }
}
