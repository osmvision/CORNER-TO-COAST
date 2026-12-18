-- The shared world, saved as one snapshot per tick. Players, crews and orders get their own tables later.
create table world (
    id smallint primary key check (id = 1),
    seed bigint not null,
    tick bigint not null,
    state jsonb not null,
    last_tick_at timestamptz not null default now()
);

alter table world enable row level security;
