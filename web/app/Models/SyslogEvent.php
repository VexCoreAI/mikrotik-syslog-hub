<?php

namespace App\Models;

use Illuminate\Database\Eloquent\Model;

class SyslogEvent extends Model
{
    protected $fillable = [
        'router_ip',
        'router_name',
        'kind',
        'severity',
        'topic',
        'actor',
        'actor_ip',
        'actor_proto',
        'title',
        'command_head',
        'menu',
        'action',
        'impact',
        'affects',
        'changed_json',
        'params_json',
        'raw_body',
        'whatsapp_message',
        'occurred_at',
    ];

    protected $casts = [
        'changed_json' => 'array',
        'params_json' => 'array',
        'occurred_at' => 'datetime',
    ];
}
