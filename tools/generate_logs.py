#!/usr/bin/env python3
"""Generate the Aethermoor server logs used by every Shardwatch exercise.

The output is fully deterministic: same seed + same scale -> byte-identical
files on any machine and any Python 3.9+ (it uses its own PRNG, not `random`).

Usage:
    python3 tools/generate_logs.py                 # default dataset -> data/shards/
    python3 tools/generate_logs.py --scale 20 --out data/big   # ~20x bigger (benchmarks)

Do not read the "exploit" section below if you want to solve the case yourself.
"""
from __future__ import annotations

import argparse
import json
import os
from dataclasses import dataclass, field

MASK64 = (1 << 64) - 1


class SplitMix64:
    """Tiny deterministic PRNG (same output everywhere)."""

    def __init__(self, seed: int) -> None:
        self.state = seed & MASK64

    def next_u64(self) -> int:
        self.state = (self.state + 0x9E3779B97F4A7C15) & MASK64
        z = self.state
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & MASK64
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & MASK64
        return z ^ (z >> 31)

    def below(self, n: int) -> int:
        return self.next_u64() % n

    def between(self, lo: int, hi: int) -> int:  # inclusive
        return lo + self.below(hi - lo + 1)

    def chance(self, pct: float) -> bool:
        return self.below(1_000_000) < int(pct * 10_000)

    def pick(self, seq):
        return seq[self.below(len(seq))]


SHARDS = 12
ZONES = [
    "ashen_vale", "brightwater", "crow_hollow", "dunmere_keep", "emberfall",
    "frostgate", "gloomwood", "highspire", "ironreach", "jade_coast",
]
ITEMS = [
    "iron_ore", "silver_ore", "wolf_pelt", "healing_potion", "mana_potion",
    "iron_sword", "oak_bow", "leather_cap", "moonpetal", "dragon_scale",
    "rune_shard", "fishing_rod", "torch", "bread", "ancient_coin",
]
MOBS = ["wolf", "bandit", "skeleton", "ice_wraith", "goblin", "giant_spider", "drake"]
CHANNELS = ["world", "trade", "guild", "party"]
CHAT_LINES = [
    "anyone up for the drake raid", "lfg dunmere keep", "wts iron sword cheap",
    "wtb moonpetal", "gg everyone", "where do i turn in the rune quest",
    "lag on this shard again?", "selling dragon scale pst", "brb", "lol",
    "guild meeting at highspire tonight", "who keeps camping the spider boss",
    "cheap gold dm me", "server feels laggy during zone transfers",
]
SYL_A = ["ka", "mor", "vel", "tha", "bri", "zan", "ory", "lu", "fen", "gar",
         "ise", "dro", "nym", "cal", "eth", "rho", "sab", "tor", "wyn", "xa"]
SYL_B = ["lith", "row", "dris", "en", "ka", "mir", "dor", "wyn", "vash", "ra",
         "thas", "nel", "quin", "bel", "ros", "iel", "gorn", "sa", "mon", "tic"]

# --- the case (spoilers below this line) -----------------------------------
CULPRIT = "Vexmira"
MULES = ["Quillon", "Daskward"]
GUILD_BANK = "Hearthbank"        # red herring: receives lots of trades (fan-IN)
MERCHANT = "Orrin_Goldhand"      # red herring: big legit trades


@dataclass
class Player:
    name: str
    shard: int
    zone: str
    gold: int
    online: bool = False
    busy_until: int = 0  # in transit / session cooldown
    logins: int = 0


@dataclass
class World:
    rng: SplitMix64
    players: dict[str, Player] = field(default_factory=dict)
    events: list[list[tuple[int, int, str]]] = field(default_factory=list)  # per shard: (tick, order, body)
    order: int = 0
    trade_id: int = 0
    duped_total: int = 0

    def emit(self, shard: int, tick: int, body: str) -> None:
        self.order += 1
        self.events[shard].append((tick, self.order, body))

    def next_trade_id(self) -> int:
        self.trade_id += 1
        return self.trade_id


def make_names(rng: SplitMix64, n: int) -> list[str]:
    names: list[str] = []
    seen = {CULPRIT, *MULES, GUILD_BANK, MERCHANT, "Mormon", "Kaka"}
    while len(names) < n:
        name = (rng.pick(SYL_A) + rng.pick(SYL_B)).capitalize()
        if rng.chance(25):
            name += rng.pick(SYL_B)
        if name not in seen:
            seen.add(name)
            names.append(name)
    return names


def login(w: World, p: Player, tick: int) -> None:
    p.online = True
    p.logins += 1
    w.emit(p.shard, tick, f"LOGIN player={p.name} gold={p.gold}")


def logout(w: World, p: Player, tick: int) -> None:
    p.online = False
    p.busy_until = tick + w.rng.between(50, 400)
    w.emit(p.shard, tick, f"LOGOUT player={p.name}")


def handoff(w: World, p: Player, tick: int, dupe_to: Player | None = None) -> None:
    """Move a player to another shard. Snapshot now, arrive later."""
    rng = w.rng
    src = p.shard
    dst = (src + rng.between(1, SHARDS - 1)) % SHARDS
    delay = rng.between(6, 30)
    snapshot_gold = p.gold
    if dupe_to is not None and p.gold > 200:
        # The exploit: trade gold away *after* the snapshot, before arrival.
        amount = min(p.gold, rng.between(800, 2500))
        trade_tick = tick + rng.between(1, delay - 2)
        p.gold -= amount
        dupe_to.gold += amount
        w.emit(src, trade_tick,
               f"TRADE id={w.next_trade_id()} from={p.name} to={dupe_to.name} gold={amount}")
        w.duped_total += amount
        dupe_to.busy_until = trade_tick + 1  # don't let the mule spend it before it's logged
    arrive = tick + delay
    p.shard = dst
    p.gold = snapshot_gold  # destination trusts the (stale) snapshot
    p.zone = rng.pick(ZONES)
    p.busy_until = arrive + 1
    w.emit(dst, arrive,
           f"HANDOFF player={p.name} from_shard={src} snapshot_tick={tick} gold={snapshot_gold}")


def same_shard_partner(w: World, p: Player, tick: int, exclude: set[str]) -> Player | None:
    rng = w.rng
    candidates = [q for q in w.players.values()
                  if q.online and q.shard == p.shard and q.busy_until <= tick
                  and q.name != p.name and q.name not in exclude]
    return rng.pick(candidates) if candidates else None


def act(w: World, p: Player, tick: int) -> None:
    rng = w.rng
    s = p.shard
    roll = rng.below(100)
    if roll < 22:
        gold = rng.between(1, 45)
        p.gold += gold
        w.emit(s, tick, f"KILL player={p.name} target={rng.pick(MOBS)} gold={gold}")
    elif roll < 37:
        w.emit(s, tick, f"LOOT player={p.name} item={rng.pick(ITEMS)} qty={rng.between(1, 5)}")
    elif roll < 47:
        qty = rng.between(1, 6)
        gold = qty * rng.between(3, 40)
        p.gold += gold
        w.emit(s, tick, f"VENDOR_SELL player={p.name} item={rng.pick(ITEMS)} qty={qty} gold={gold}")
    elif roll < 55:
        qty = rng.between(1, 3)
        gold = qty * rng.between(5, 60)
        if p.gold >= gold:
            p.gold -= gold
            w.emit(s, tick, f"VENDOR_BUY player={p.name} item={rng.pick(ITEMS)} qty={qty} gold={gold}")
    elif roll < 61:
        cost = rng.between(10, 120)
        if p.gold >= cost:
            p.gold -= cost
            w.emit(s, tick, f"CRAFT player={p.name} item={rng.pick(ITEMS)} cost={cost}")
    elif roll < 69:
        to = rng.pick([z for z in ZONES if z != p.zone])
        w.emit(s, tick, f"ZONE player={p.name} from={p.zone} to={to}")
        p.zone = to
    elif roll < 77:
        q = same_shard_partner(w, p, tick, {CULPRIT, *MULES})
        if q and p.gold > 20:
            amount = rng.between(5, max(5, min(p.gold, 300)))
            if rng.chance(15) and rng.chance(50):
                bank = w.players[GUILD_BANK]
                if bank.online and bank.shard == s and bank.busy_until <= tick:
                    q = bank
            p.gold -= amount
            q.gold += amount
            w.emit(s, tick, f"TRADE id={w.next_trade_id()} from={p.name} to={q.name} gold={amount}")
    elif roll < 92:
        msg = rng.pick(CHAT_LINES)
        w.emit(s, tick, f'CHAT player={p.name} channel={rng.pick(CHANNELS)} msg="{msg}"')
    elif roll < 96:
        handoff(w, p, tick)
    else:
        logout(w, p, tick)


def mule_sell(w: World, mule: Player, tick: int) -> None:
    """Mules sell duped gold in small chunks to many different buyers."""
    rng = w.rng
    buyers = [q for q in w.players.values()
              if q.online and q.shard == mule.shard and q.busy_until <= tick
              and q.name not in {CULPRIT, *MULES, GUILD_BANK}]
    if not buyers or mule.gold < 150:
        return
    for _ in range(rng.between(4, 8)):
        b = rng.pick(buyers)
        amount = rng.between(60, 180)
        if mule.gold < amount:
            break
        mule.gold -= amount
        b.gold += amount
        w.emit(mule.shard, tick, f"TRADE id={w.next_trade_id()} from={mule.name} to={b.name} gold={amount}")
        tick += rng.between(1, 4)


def merchant_trade(w: World, m: Player, tick: int) -> None:
    rng = w.rng
    q = same_shard_partner(w, m, tick, {CULPRIT, *MULES})
    if q is None:
        return
    amount = rng.between(1500, 4000)
    # money flows both ways, like a real big trader
    if rng.chance(50) and m.gold >= amount:
        m.gold -= amount
        q.gold += amount
        w.emit(m.shard, tick, f"TRADE id={w.next_trade_id()} from={m.name} to={q.name} gold={amount}")
    elif q.gold >= 200:
        amount = min(amount, q.gold)
        q.gold -= amount
        m.gold += amount
        w.emit(m.shard, tick, f"TRADE id={w.next_trade_id()} from={q.name} to={m.name} gold={amount}")


GARBAGE_TEMPLATES = [
    "",
    "tick= shard=3 seq=1 KILL player=Nobody target=wolf gold=5",
    "tick={t} shard={s} seq=0 TRAED from=Ghost to=Ghost gold=10",
    "tick={t} shard={s} seq=0 KILL player=Ghost target=wolf gold=lots",
    "tick={t} shard={s} seq=0 LOGIN gold=100",
    "tick={t} shard={s} seq=0 CHAT player=Ghost channel=world msg=\"unterminated",
    "tick={t} shard={s} seq=0",
    "!!! shard {s} watchdog: tick budget exceeded !!!",
    "tick={t} shard={s} seq=0 VENDOR_SELL player=Ghost item=bread qty=-2 gold=4",
    "tick={t} shard=99x seq=0 LOGOUT player=Ghost",
]


def generate(seed: int, scale: int, out: str) -> dict:
    rng = SplitMix64(seed)
    w = World(rng=rng, events=[[] for _ in range(SHARDS)])
    n_players = 260 * max(1, scale // 4 + 1)
    for name in make_names(rng, n_players):
        w.players[name] = Player(name, rng.below(SHARDS), rng.pick(ZONES), rng.between(20, 600))
    for name in [CULPRIT, *MULES]:
        w.players[name] = Player(name, 4, "ironreach", rng.between(300, 900))
    w.players[GUILD_BANK] = Player(GUILD_BANK, 2, "highspire", 5000)
    w.players[MERCHANT] = Player(MERCHANT, 7, "jade_coast", 25000)

    ticks = 20_000 * scale
    culprit = w.players[CULPRIT]
    mules = [w.players[m] for m in MULES]
    special = {CULPRIT, *MULES, MERCHANT}
    dupes_left = 24 * scale
    roster = list(w.players.values())
    for tick in range(ticks):
        # ordinary population: a handful of actions per tick
        for _ in range(rng.between(0, 3)):
            p = roster[rng.below(len(roster))]
            if p.name in special or p.busy_until > tick:
                continue
            if not p.online:
                if rng.chance(40):
                    login(w, p, tick)
                continue
            act(w, p, tick)

        # the special cast
        if tick % 7 == 0:
            for p in [culprit, *mules, w.players[MERCHANT]]:
                if p.busy_until > tick:
                    continue
                if not p.online:
                    login(w, p, tick)
                    continue
                if p is culprit:
                    mule = next((m for m in mules if m.shard == p.shard and m.online and m.busy_until <= tick), None)
                    if dupes_left > 0 and mule and rng.chance(6):
                        handoff(w, p, tick, dupe_to=mule)
                        dupes_left -= 1
                    elif rng.chance(70):
                        act_quiet(w, p, tick)
                elif p.name in MULES:
                    if p.shard != culprit.shard and culprit.busy_until <= tick and rng.chance(20):
                        follow(w, p, culprit, tick)
                    elif rng.chance(12):
                        mule_sell(w, p, tick)
                    elif rng.chance(30):
                        act_quiet(w, p, tick)
                else:
                    if rng.chance(8):
                        merchant_trade(w, p, tick)
                    elif rng.chance(30):
                        act_quiet(w, p, tick)

        # bank logs in on shard 2 and just sits there
        bank = w.players[GUILD_BANK]
        if not bank.online:
            login(w, bank, tick)

    # write files
    os.makedirs(out, exist_ok=True)
    total_lines = 0
    for s in range(SHARDS):
        evs = sorted(w.events[s])  # by tick, then creation order
        lines = []
        for seq, (tick, _order, body) in enumerate(evs, start=1):
            lines.append(f"tick={tick} shard={s} seq={seq} {body}")
            if rng.chance(0.4):
                tpl = rng.pick(GARBAGE_TEMPLATES)
                lines.append(tpl.format(t=tick, s=s))
        path = os.path.join(out, f"shard-{s:02d}.log")
        with open(path, "w", encoding="utf-8", newline="\n") as f:
            f.write("\n".join(lines) + "\n")
        total_lines += len(lines)
    import hashlib
    answer = hashlib.sha256(f"{CULPRIT.lower()}:{w.duped_total}".encode()).hexdigest()
    with open(os.path.join(out, "ANSWER.sha256"), "w", encoding="utf-8") as f:
        f.write(answer + "\n")
    return {"lines": total_lines, "players": len(w.players), "duped": w.duped_total}


def act_quiet(w: World, p: Player, tick: int) -> None:
    """Like act() but the special cast never randomly hands off or logs out."""
    rng = w.rng
    roll = rng.below(100)
    s = p.shard
    if roll < 40:
        gold = rng.between(1, 45)
        p.gold += gold
        w.emit(s, tick, f"KILL player={p.name} target={rng.pick(MOBS)} gold={gold}")
    elif roll < 60:
        w.emit(s, tick, f"LOOT player={p.name} item={rng.pick(ITEMS)} qty={rng.between(1, 5)}")
    elif roll < 75:
        to = rng.pick([z for z in ZONES if z != p.zone])
        w.emit(s, tick, f"ZONE player={p.name} from={p.zone} to={to}")
        p.zone = to
    else:
        msg = rng.pick(CHAT_LINES)
        w.emit(s, tick, f'CHAT player={p.name} channel={rng.pick(CHANNELS)} msg="{msg}"')


def follow(w: World, mule: Player, target: Player, tick: int) -> None:
    """Mule hands off to the culprit's shard (honest handoff)."""
    rng = w.rng
    src = mule.shard
    delay = rng.between(6, 30)
    arrive = tick + delay
    mule.shard = target.shard
    mule.busy_until = arrive + 1
    w.emit(mule.shard, arrive,
           f"HANDOFF player={mule.name} from_shard={src} snapshot_tick={tick} gold={mule.gold}")


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--seed", type=int, default=20261206)
    ap.add_argument("--scale", type=int, default=1, help="dataset size multiplier (default 1)")
    ap.add_argument("--out", default=os.path.join(os.path.dirname(__file__), "..", "data", "shards"))
    args = ap.parse_args()
    stats = generate(args.seed, args.scale, args.out)
    print(f"wrote {stats['lines']} lines for {stats['players']} players to {os.path.normpath(args.out)}")


if __name__ == "__main__":
    main()
