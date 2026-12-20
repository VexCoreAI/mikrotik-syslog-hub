@extends('layout')
@section('title', 'Routers · MikroTik Syslog Hub')

@section('content')
<div class="grid md:grid-cols-3 gap-6">
    <div class="rounded-xl border border-slate-800 bg-slate-900 p-5 h-fit">
        <h2 class="text-base font-semibold mb-4">Add Router</h2>
        <form method="POST" action="{{ route('routers.store') }}" class="space-y-3">
            @csrf
            <div>
                <label class="block text-xs text-slate-400 mb-1">Router IP</label>
                <input type="text" name="ip_address" required placeholder="192.0.2.1"
                    class="w-full bg-slate-950 border border-slate-700 rounded-lg px-3 py-2 text-sm">
            </div>
            <div>
                <label class="block text-xs text-slate-400 mb-1">Display Name</label>
                <input type="text" name="name" required placeholder="Core Router"
                    class="w-full bg-slate-950 border border-slate-700 rounded-lg px-3 py-2 text-sm">
            </div>
            <div>
                <label class="block text-xs text-slate-400 mb-1">Zabbix Host (optional)</label>
                <input type="text" name="zabbix_host" placeholder="RTR-CORE-01"
                    class="w-full bg-slate-950 border border-slate-700 rounded-lg px-3 py-2 text-sm">
            </div>
            <label class="flex items-center gap-2 text-xs text-slate-300">
                <input type="checkbox" name="is_active" value="1" checked class="rounded bg-slate-800 border-slate-600">
                Active
            </label>
            <button type="submit" class="w-full bg-sky-600 hover:bg-sky-500 text-white text-sm font-medium py-2 rounded-lg">
                Save Router
            </button>
        </form>
    </div>

    <div class="md:col-span-2 rounded-xl border border-slate-800 bg-slate-900 overflow-hidden">
        <div class="px-5 py-4 border-b border-slate-800 flex items-center justify-between">
            <h2 class="text-base font-semibold">Registered Routers</h2>
            <span class="text-xs text-slate-400">Unknown IPs are auto-discovered on first syslog</span>
        </div>
        <div class="divide-y divide-slate-800">
            @forelse ($routers as $router)
                <form method="POST" action="{{ route('routers.update', $router) }}" class="p-4 flex flex-wrap items-center gap-3">
                    @csrf
                    @method('PUT')
                    <div class="w-36 font-mono text-xs text-sky-300">{{ $router->ip_address }}</div>
                    <input type="text" name="name" value="{{ $router->name }}" class="bg-slate-950 border border-slate-700 rounded px-2.5 py-1 text-sm flex-1 min-w-[140px]">
                    <input type="text" name="zabbix_host" value="{{ $router->zabbix_host }}" placeholder="Zabbix host" class="bg-slate-950 border border-slate-700 rounded px-2.5 py-1 text-sm w-40">
                    <label class="flex items-center gap-1.5 text-xs text-slate-300">
                        <input type="checkbox" name="is_active" value="1" @checked($router->is_active)>
                        Active
                    </label>
                    <button type="submit" class="text-xs bg-slate-800 hover:bg-slate-700 px-3 py-1.5 rounded">Update</button>
                    <button type="submit" form="del-{{ $router->id }}" class="text-xs text-rose-400 hover:text-rose-300 px-2 py-1.5">Delete</button>
                </form>
                <form id="del-{{ $router->id }}" method="POST" action="{{ route('routers.destroy', $router) }}" class="hidden">
                    @csrf @method('DELETE')
                </form>
            @empty
                <div class="p-8 text-center text-sm text-slate-500">No routers registered yet.</div>
            @endforelse
        </div>
    </div>
</div>
@endsection
