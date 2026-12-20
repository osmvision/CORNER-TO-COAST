-- Saved lives: every player keeps up to three, each its own world that moves only when the player
-- ends a week. The summary is what the slot menu shows without loading the world.
create table saves (
    owner text not null,
    slot smallint not null check (slot between 1 and 3),
    summary jsonb not null,
    state jsonb not null,
    saved_at timestamptz not null default now(),
    primary key (owner, slot)
);

alter table saves enable row level security;

-- The slot each player plays in.
create table save_choice (
    owner text primary key,
    slot smallint not null check (slot between 1 and 3)
);

alter table save_choice enable row level security;
