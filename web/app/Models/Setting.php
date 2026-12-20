<?php

namespace App\Models;

use Illuminate\Database\Eloquent\Model;

class Setting extends Model
{
    protected $primaryKey = 'key';
    public $incrementing = false;
    protected $keyType = 'string';

    protected $fillable = ['key', 'value'];

    public static function getValue(string $key, mixed $default = null): mixed
    {
        return static::query()->find($key)?->value ?? $default;
    }

    public static function setValue(string $key, mixed $value): void
    {
        static::query()->updateOrCreate(
            ['key' => $key],
            ['value' => is_bool($value) ? ($value ? '1' : '0') : (string) $value]
        );
    }

    public static function asIngestorConfig(): array
    {
        $all = static::query()->pluck('value', 'key');
        $routers = Router::query()
            ->where('is_active', true)
            ->get()
            ->mapWithKeys(fn (Router $r) => [
                $r->ip_address => [
                    'name' => $r->name,
                    'zabbix_host' => $r->zabbix_host ?: $r->name,
                ],
            ])
            ->all();

        return [
            'routers' => $routers,
            'waha' => [
                'enabled' => ($all['waha_enabled'] ?? '0') === '1',
                'url' => $all['waha_url'] ?? '',
                'api_key' => $all['waha_api_key'] ?? '',
                'session' => $all['waha_session'] ?? 'default',
                'dedup_seconds' => (int) ($all['waha_dedup_seconds'] ?? 120),
                'groups' => [
                    'critical' => $all['waha_group_critical'] ?? '',
                    'config_change' => $all['waha_group_change'] ?? '',
                    'login_fail' => $all['waha_group_login_fail'] ?? '',
                    'syslog' => $all['waha_group_syslog'] ?? '',
                ],
            ],
            'zabbix' => [
                'enabled' => ($all['zabbix_enabled'] ?? '0') === '1',
                'host' => $all['zabbix_host'] ?? '',
                'port' => (int) ($all['zabbix_port'] ?? 10051),
            ],
            'primary_tz_label' => $all['primary_tz_label'] ?? 'WIB',
            'primary_tz_offset_hours' => (int) ($all['primary_tz_offset_hours'] ?? 7),
            'secondary_tz_label' => ($all['secondary_tz_label'] ?? 'WIT') ?: null,
            'secondary_tz_offset_hours' => isset($all['secondary_tz_offset_hours']) && $all['secondary_tz_offset_hours'] !== ''
                ? (int) $all['secondary_tz_offset_hours']
                : null,
        ];
    }
}
