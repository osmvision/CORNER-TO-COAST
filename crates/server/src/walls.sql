-- The front page of every life a player finished. It stays when the life itself is erased.
-- Runs at every start: each statement must be safe to run again.
create table if not exists walls (
    owner text not null,
    life text not null,
    page jsonb not null,
    pinned_at timestamptz not null default now(),
    primary key (owner, life)
);

alter table walls enable row level security;
