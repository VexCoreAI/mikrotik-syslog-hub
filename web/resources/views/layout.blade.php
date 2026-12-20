<!DOCTYPE html>
<html lang="en" class="dark">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>@yield('title', 'MikroTik Syslog Hub')</title>
    <script src="https://cdn.tailwindcss.com"></script>
    <script defer src="https://cdn.jsdelivr.net/npm/alpinejs@3.x.x/dist/cdn.min.js"></script>
</head>
<body class="bg-slate-950 text-slate-100 min-h-screen flex flex-col">
    <header class="border-b border-slate-800 bg-slate-900/80 backdrop-blur sticky top-0 z-30">
        <div class="max-w-7xl mx-auto px-4 sm:px-6 h-14 flex items-center justify-between">
            <div class="flex items-center gap-6">
                <a href="{{ route('dashboard') }}" class="flex items-center gap-2 font-semibold text-white">
                    <span class="inline-block w-2.5 h-2.5 rounded-full bg-emerald-400"></span>
                    <span>MikroTik Syslog Hub</span>
                </a>
                <nav class="flex items-center gap-1 text-sm">
                    <a href="{{ route('dashboard') }}" class="px-3 py-1.5 rounded-md {{ request()->routeIs('dashboard') ? 'bg-slate-800 text-white' : 'text-slate-400 hover:text-white' }}">Dashboard</a>
                    <a href="{{ route('routers.index') }}" class="px-3 py-1.5 rounded-md {{ request()->routeIs('routers.*') ? 'bg-slate-800 text-white' : 'text-slate-400 hover:text-white' }}">Routers</a>
                    <a href="{{ route('settings.index') }}" class="px-3 py-1.5 rounded-md {{ request()->routeIs('settings.*') ? 'bg-slate-800 text-white' : 'text-slate-400 hover:text-white' }}">Settings</a>
                </nav>
            </div>
            <div class="text-xs text-slate-400 hidden sm:block">
                Rust Ingestor + Laravel Hub
            </div>
        </div>
    </header>

    <main class="max-w-7xl w-full mx-auto px-4 sm:px-6 py-6 flex-1">
        @if (session('status'))
            <div class="mb-4 rounded-lg border border-emerald-700/60 bg-emerald-950/60 px-4 py-2.5 text-sm text-emerald-200">
                {{ session('status') }}
            </div>
        @endif
        @if (session('error'))
            <div class="mb-4 rounded-lg border border-rose-700/60 bg-rose-950/60 px-4 py-2.5 text-sm text-rose-200">
                {{ session('error') }}
            </div>
        @endif
        @yield('content')
    </main>
</body>
</html>
