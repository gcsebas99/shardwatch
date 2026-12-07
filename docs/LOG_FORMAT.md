# Aethermoor server log format

Every shard writes one UTF-8 text file, one event per line (`data/shards/shard-NN.log`).

```
tick=1042 shard=4 seq=377 TRADE id=88 from=Brimir to=Calwyn gold=120
tick=1043 shard=4 seq=378 CHAT player=Calwyn channel=trade msg="wts iron sword cheap"
```

## Header

The first three tokens are always, in this order:

| Token   | Type  | Meaning                                                          |
|---------|-------|------------------------------------------------------------------|
| `tick`  | `u64` | Global server tick. All shards share the same clock.              |
| `shard` | `u8`  | Shard that wrote the line (0–11).                                 |
| `seq`   | `u64` | Per-shard sequence number. Strictly increasing inside one file.   |

The fourth token is the **event kind**, in `UPPER_SNAKE_CASE`. Everything after it is
`key=value` fields. Values have no spaces, except quoted values (`msg="..."`), which may
contain spaces but never a `"`. Field order is not guaranteed, and unknown extra fields
must be ignored (the game team keeps adding fields).

Inside one file, lines are sorted by `tick`. Several events can share a tick.

## Event kinds

| Kind          | Fields                                        | Gold effect                         |
|---------------|-----------------------------------------------|-------------------------------------|
| `LOGIN`       | `player`, `gold` (balance at login)           | balance **set** to `gold`           |
| `LOGOUT`      | `player`                                      | —                                   |
| `ZONE`        | `player`, `from`, `to`                        | —                                   |
| `KILL`        | `player`, `target`, `gold`                    | `+gold` (gold enters the economy)   |
| `LOOT`        | `player`, `item`, `qty` (`u32`)               | —                                   |
| `VENDOR_SELL` | `player`, `item`, `qty`, `gold`               | `+gold` (enters the economy)        |
| `VENDOR_BUY`  | `player`, `item`, `qty`, `gold`               | `-gold` (leaves the economy)        |
| `CRAFT`       | `player`, `item`, `cost`                      | `-cost` (leaves the economy)        |
| `TRADE`       | `id`, `from`, `to`, `gold`                    | moves `gold` from `from` to `to`    |
| `HANDOFF`     | `player`, `from_shard`, `snapshot_tick`, `gold` | balance **set** to `gold`         |
| `CHAT`        | `player`, `channel`, `msg` (quoted)           | —                                   |

All gold amounts, `qty`, `cost`, `id`, `tick`, `seq` and `snapshot_tick` are unsigned
integers. `shard` and `from_shard` are `u8`.

### About `HANDOFF`

Players can travel between shards. When that happens, the **source** shard takes a
snapshot of the player's state at `snapshot_tick` and sends it to the **destination**
shard. The destination logs a `HANDOFF` line when the player arrives (a few ticks later)
and trusts the snapshot's `gold` value. The source shard logs nothing.

During the transfer the player is "in transit" and should not be able to do anything.

## Malformed lines

The servers are under load and the logging pipeline is not perfect. Expect a small number
of lines that are empty, truncated, misspelled or have nonsense values. Parsers must
**count and skip** them, never crash on them.
