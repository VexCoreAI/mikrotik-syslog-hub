@extends('layout')
@section('title', 'Dashboard · MikroTik Syslog Hub')

@section('content')
<div x-data="{ selected: null, autoRefresh: false }" x-init="setInterval(() => { if (autoRefresh) window.location.reload() }, 10000)">
    <div class="grid grid-cols-2 md:grid-cols-5 gap-3 mb-6">
        <div class="rounded-xl border border-slate-800 bg-slate-900 p-4">
            <div class="text-xs text-slate-400">Events (24h)</div>
            <div class="text-2xl font-bold mt-1">{{ $stats['total_24h'] }}</div>
        </div>
        <div class="rounded-xl border border-slate-800 bg-slate-900 p-4">
            <div class="text-xs text-slate-400">Config Changes (24h)</div>
            <div class="text-2xl font-bold text-sky-400 mt-1">{{ $stats['changes_24h'] }}</div>
        </div>
        <div class="rounded-xl border border-slate-800 bg-slate-900 p-4">
            <div class="text-xs text-slate-400">Critical / Reboot (24h)</div>
            <div class="text-2xl font-bold text-rose-400 mt-1">{{ $stats['critical_24h'] }}</div>
        </div>
        <div class="rounded-xl border border-slate-800 bg-slate-900 p-4">
            <div class="text-xs text-slate-400">Login Failures (24h)</div>
            <div class="text-2xl font-bold text-amber-400 mt-1">{{ $stats['login_fail_24h'] }}</div>
        </div>
        <div class="rounded-xl border border-slate-800 bg-slate-900 p-4">
            <div class="text-xs text-slate-400">Active Routers</div>
            <div class="text-2xl font-bold text-emerald-400 mt-1">{{ $stats['routers_count'] }}</div>
        </div>
    </div>

    <form method="GET" class="flex flex-wrap items-center gap-2 mb-4">
        <input type="text" name="q" value="{{ request('q') }}" placeholder="Search title, affects, actor, command..."
            class="bg-slate-900 border border-slate-700 rounded-lg px-3 py-1.5 text-sm w-64 focus:outline-none focus:border-sky-500">
        <select name="router_ip" class="bg-slate-900 border border-slate-700 rounded-lg px-3 py-1.5 text-sm">
            <option value="">All Routers</option>
            @foreach ($routers as $r)
                <option value="{{ $r->ip_address }}" @selected(request('router_ip') === $r->ip_address)>{{ $r->name }} ({{ $r->ip_address }})</option>
            @endforeach
        </select>
        <select name="kind" class="bg-slate-900 border border-slate-700 rounded-lg px-3 py-1.5 text-sm">
            <option value="">All Types</option>
            <option value="change" @selected(request('kind') === 'change')>Config Change</option>
            <option value="critical" @selected(request('kind') === 'critical')>Critical / Reboot</option>
            <option value="login_fail" @selected(request('kind') === 'login_fail')>Login Fail</option>
            <option value="login_ok" @selected(request('kind') === 'login_ok')>Login OK</option>
            <option value="syslog" @selected(request('kind') === 'syslog')>Syslog</option>
        </select>
        <button type="submit" class="bg-sky-600 hover:bg-sky-500 text-white text-sm px-4 py-1.5 rounded-lg">Filter</button>
        <label class="ml-auto flex items-center gap-2 text-xs text-slate-400 cursor-pointer">
            <input type="checkbox" x-model="autoRefresh" class="rounded bg-slate-800 border-slate-600">
            Auto-refresh (10s)
        </label>
    </form>

    <div class="rounded-xl border border-slate-800 bg-slate-900 overflow-hidden">
        <div class="overflow-x-auto">
            <table class="w-full text-sm text-left">
                <thead class="bg-slate-800/70 text-xs uppercase text-slate-400">
                    <tr>
                        <th class="px-4 py-3">Time</th>
                        <th class="px-4 py-3">Router</th>
                        <th class="px-4 py-3">Type</th>
                        <th class="px-4 py-3">Summary &amp; Affects</th>
                        <th class="px-4 py-3">Actor</th>
                        <th class="px-4 py-3 text-right">Details</th>
                    </tr>
                </thead>
                <tbody class="divide-y divide-slate-800">
                    @forelse ($events as $ev)
                        <tr class="hover:bg-slate-800/40">
                            <td class="px-4 py-3 whitespace-nowrap text-xs text-slate-400">
                                {{ $ev->occurred_at?->format('Y-m-d H:i:s') }}
                            </td>
                            <td class="px-4 py-3 whitespace-nowrap">
                                <div class="font-medium text-slate-200">{{ $ev->router_name }}</div>
                                <div class="text-xs text-slate-500">{{ $ev->router_ip }}</div>
                            </td>
                            <td class="px-4 py-3 whitespace-nowrap">
                                @php
                                    $badge = match($ev->kind) {
                                        'critical' => 'bg-rose-950 text-rose-300 border-rose-800',
                                        'change' => 'bg-sky-950 text-sky-300 border-sky-800',
                                        'login_fail' => 'bg-amber-950 text-amber-300 border-amber-800',
                                        default => 'bg-slate-800 text-slate-300 border-slate-700',
                                    };
                                @endphp
                                <span class="px-2 py-0.5 text-xs rounded-full border {{ $badge }}">{{ $ev->kind }}</span>
                            </td>
                            <td class="px-4 py-3">
                                <div class="font-medium text-slate-100">{{ $ev->title }}</div>
                                @if ($ev->impact)
                                    <div class="text-xs text-amber-300/90 mt-0.5">Impact: {{ $ev->impact }}</div>
                                @endif
                                @if ($ev->affects)
                                    <div class="text-xs text-emerald-300/90 mt-0.5">Affects: {{ $ev->affects }}</div>
                                @endif
                                @if ($ev->command_head)
                                    <code class="inline-block mt-1 text-xs bg-slate-950 border border-slate-800 px-2 py-0.5 rounded text-slate-300">{{ $ev->command_head }}</code>
                                @endif
                            </td>
                            <td class="px-4 py-3 whitespace-nowrap text-xs text-slate-300">
                                @if ($ev->actor)
                                    <div>{{ $ev->actor }}</div>
                                    <div class="text-slate-500">{{ $ev->actor_proto }} {{ $ev->actor_ip }}</div>
                                @else
                                    <span class="text-slate-600">—</span>
                                @endif
                            </td>
                            <td class="px-4 py-3 text-right">
                                <button type="button" @click="selected = {{ Illuminate\Support\Js::from($ev) }}"
                                    class="text-xs text-sky-400 hover:text-sky-300 font-medium">Inspect</button>
                            </td>
                        </tr>
                    @empty
                        <tr>
                            <td colspan="6" class="px-4 py-10 text-center text-slate-500">
                                No syslog events yet. Point MikroTik remote logging to UDP/TCP port 5514.
                            </td>
                        </tr>
                    @endforelse
                </tbody>
            </table>
        </div>
    </div>

    <div class="mt-4">{{ $events->links() }}</div>

    <!-- Event Inspector Modal -->
    <div x-show="selected" x-cloak class="fixed inset-0 z-50 bg-black/70 flex items-center justify-center p-4" @click.self="selected = null">
        <div class="bg-slate-900 border border-slate-700 rounded-xl max-w-2xl w-full max-h-[85vh] overflow-y-auto p-6 space-y-4">
            <div class="flex items-start justify-between">
                <div>
                    <h3 class="text-lg font-semibold text-white" x-text="selected?.title"></h3>
                    <p class="text-xs text-slate-400" x-text="(selected?.router_name || '') + ' · ' + (selected?.router_ip || '')"></p>
                </div>
                <button @click="selected = null" class="text-slate-400 hover:text-white text-sm">Close</button>
            </div>
            <template x-if="selected?.impact">
                <div class="text-xs bg-slate-950 border border-slate-800 rounded-lg p-3">
                    <div class="text-amber-300 font-semibold">Impact: <span class="font-normal text-slate-200" x-text="selected.impact"></span></div>
                    <template x-if="selected?.affects">
                        <div class="text-emerald-300 font-semibold mt-1">Affects: <span class="font-normal text-slate-200" x-text="selected.affects"></span></div>
                    </template>
                </div>
            </template>
            <template x-if="selected?.whatsapp_message">
                <div>
                    <div class="text-xs uppercase text-slate-400 mb-1">WhatsApp Message Preview</div>
                    <pre class="bg-slate-950 border border-slate-800 rounded-lg p-3 text-xs text-slate-200 whitespace-pre-wrap font-mono" x-text="selected.whatsapp_message"></pre>
                </div>
            </template>
            <div>
                <div class="text-xs uppercase text-slate-400 mb-1">Raw Syslog Body</div>
                <pre class="bg-slate-950 border border-slate-800 rounded-lg p-3 text-xs text-slate-400 whitespace-pre-wrap font-mono" x-text="selected?.raw_body"></pre>
            </div>
        </div>
    </div>
</div>
@endsection
