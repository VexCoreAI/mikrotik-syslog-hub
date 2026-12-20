@extends('layout')
@section('title', 'Settings · MikroTik Syslog Hub')

@section('content')
<div class="max-w-3xl space-y-6">
    <form method="POST" action="{{ route('settings.update') }}" class="space-y-6">
        @csrf

        <!-- WAHA / WhatsApp -->
        <div class="rounded-xl border border-slate-800 bg-slate-900 p-5 space-y-4">
            <div class="flex items-center justify-between">
                <div>
                    <h2 class="text-base font-semibold">WhatsApp Relay (WAHA)</h2>
                    <p class="text-xs text-slate-400">Forward parsed syslog alerts and config changes to WhatsApp groups</p>
                </div>
                <label class="flex items-center gap-2 text-sm">
                    <input type="checkbox" name="waha_enabled" value="1" @checked(($settings['waha_enabled'] ?? '0') === '1')>
                    Enabled
                </label>
            </div>
            <div class="grid sm:grid-cols-2 gap-3">
                <div>
                    <label class="block text-xs text-slate-400 mb-1">WAHA Base URL</label>
                    <input type="url" name="waha_url" value="{{ $settings['waha_url'] ?? '' }}" placeholder="http://waha:3000"
                        class="w-full bg-slate-950 border border-slate-700 rounded-lg px-3 py-2 text-sm">
                </div>
                <div>
                    <label class="block text-xs text-slate-400 mb-1">WAHA API Key</label>
                    <input type="password" name="waha_api_key" value="{{ $settings['waha_api_key'] ?? '' }}"
                        class="w-full bg-slate-950 border border-slate-700 rounded-lg px-3 py-2 text-sm">
                </div>
                <div>
                    <label class="block text-xs text-slate-400 mb-1">Session Name</label>
                    <input type="text" name="waha_session" value="{{ $settings['waha_session'] ?? 'default' }}"
                        class="w-full bg-slate-950 border border-slate-700 rounded-lg px-3 py-2 text-sm">
                </div>
                <div>
                    <label class="block text-xs text-slate-400 mb-1">Dedup Window (seconds)</label>
                    <input type="number" name="waha_dedup_seconds" value="{{ $settings['waha_dedup_seconds'] ?? 120 }}"
                        class="w-full bg-slate-950 border border-slate-700 rounded-lg px-3 py-2 text-sm">
                </div>
            </div>
            <div class="grid sm:grid-cols-2 gap-3 pt-2 border-t border-slate-800">
                <div>
                    <label class="block text-xs text-slate-400 mb-1">Critical / Reboot Chat ID</label>
                    <input type="text" name="waha_group_critical" value="{{ $settings['waha_group_critical'] ?? '' }}" placeholder="120363...@g.us"
                        class="w-full bg-slate-950 border border-slate-700 rounded-lg px-3 py-2 text-sm">
                </div>
                <div>
                    <label class="block text-xs text-slate-400 mb-1">Config Change Chat ID</label>
                    <input type="text" name="waha_group_change" value="{{ $settings['waha_group_change'] ?? '' }}" placeholder="120363...@g.us"
                        class="w-full bg-slate-950 border border-slate-700 rounded-lg px-3 py-2 text-sm">
                </div>
                <div>
                    <label class="block text-xs text-slate-400 mb-1">Login Fail Chat ID</label>
                    <input type="text" name="waha_group_login_fail" value="{{ $settings['waha_group_login_fail'] ?? '' }}" placeholder="120363...@g.us"
                        class="w-full bg-slate-950 border border-slate-700 rounded-lg px-3 py-2 text-sm">
                </div>
                <div>
                    <label class="block text-xs text-slate-400 mb-1">Generic Syslog Chat ID</label>
                    <input type="text" name="waha_group_syslog" value="{{ $settings['waha_group_syslog'] ?? '' }}" placeholder="120363...@g.us"
                        class="w-full bg-slate-950 border border-slate-700 rounded-lg px-3 py-2 text-sm">
                </div>
            </div>
        </div>

        <!-- Zabbix Trapper -->
        <div class="rounded-xl border border-slate-800 bg-slate-900 p-5 space-y-4">
            <div class="flex items-center justify-between">
                <div>
                    <h2 class="text-base font-semibold">Zabbix Trapper Forwarding</h2>
                    <p class="text-xs text-slate-400">Send enriched events to Zabbix items (mikrotik.syslog.event / alert)</p>
                </div>
                <label class="flex items-center gap-2 text-sm">
                    <input type="checkbox" name="zabbix_enabled" value="1" @checked(($settings['zabbix_enabled'] ?? '0') === '1')>
                    Enabled
                </label>
            </div>
            <div class="grid sm:grid-cols-2 gap-3">
                <div>
                    <label class="block text-xs text-slate-400 mb-1">Zabbix Server / Proxy Host</label>
                    <input type="text" name="zabbix_host" value="{{ $settings['zabbix_host'] ?? '' }}" placeholder="zabbix-server"
                        class="w-full bg-slate-950 border border-slate-700 rounded-lg px-3 py-2 text-sm">
                </div>
                <div>
                    <label class="block text-xs text-slate-400 mb-1">Trapper Port</label>
                    <input type="number" name="zabbix_port" value="{{ $settings['zabbix_port'] ?? 10051 }}"
                        class="w-full bg-slate-950 border border-slate-700 rounded-lg px-3 py-2 text-sm">
                </div>
            </div>
        </div>

        <!-- Timezone -->
        <div class="rounded-xl border border-slate-800 bg-slate-900 p-5 space-y-4">
            <h2 class="text-base font-semibold">Notification Timezone</h2>
            <div class="grid sm:grid-cols-4 gap-3">
                <div>
                    <label class="block text-xs text-slate-400 mb-1">Primary Label</label>
                    <input type="text" name="primary_tz_label" value="{{ $settings['primary_tz_label'] ?? 'WIB' }}"
                        class="w-full bg-slate-950 border border-slate-700 rounded-lg px-3 py-2 text-sm">
                </div>
                <div>
                    <label class="block text-xs text-slate-400 mb-1">Primary UTC Offset</label>
                    <input type="number" name="primary_tz_offset_hours" value="{{ $settings['primary_tz_offset_hours'] ?? 7 }}"
                        class="w-full bg-slate-950 border border-slate-700 rounded-lg px-3 py-2 text-sm">
                </div>
                <div>
                    <label class="block text-xs text-slate-400 mb-1">Secondary Label</label>
                    <input type="text" name="secondary_tz_label" value="{{ $settings['secondary_tz_label'] ?? 'WIT' }}"
                        class="w-full bg-slate-950 border border-slate-700 rounded-lg px-3 py-2 text-sm">
                </div>
                <div>
                    <label class="block text-xs text-slate-400 mb-1">Secondary UTC Offset</label>
                    <input type="number" name="secondary_tz_offset_hours" value="{{ $settings['secondary_tz_offset_hours'] ?? 9 }}"
                        class="w-full bg-slate-950 border border-slate-700 rounded-lg px-3 py-2 text-sm">
                </div>
            </div>
        </div>

        <button type="submit" class="bg-sky-600 hover:bg-sky-500 text-white text-sm font-medium px-5 py-2.5 rounded-lg">
            Save All Settings
        </button>
    </form>

    <form method="POST" action="{{ route('settings.test_waha') }}" class="rounded-xl border border-slate-800 bg-slate-900 p-5 flex items-center justify-between">
        @csrf
        <div>
            <div class="text-sm font-medium">Test WAHA Delivery</div>
            <div class="text-xs text-slate-400">Sends a test message to the Config Change group</div>
        </div>
        <button type="submit" class="bg-emerald-700 hover:bg-emerald-600 text-white text-xs font-medium px-4 py-2 rounded-lg">
            Send Test Message
        </button>
    </form>
</div>
@endsection
