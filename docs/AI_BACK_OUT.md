# Backing out of dead-end bays

OMSI's AI cannot reverse, so maps with nose-in terminal bays make the bus spin round at the
far end of the bay. A map that has `ai_back_out.cfg` in its folder (the one the game reads its
`global.cfg` from) has its timetable buses back out instead. Without the file
nothing changes. An empty file turns it on with the defaults.

A standing bus backs out when its track turns tighter than a bus can drive just ahead of it
and no stop is left to serve before that turn. It reverses to the fork that leads back onto
its route and drives on.

```
# key = value; every line is optional
speed = 1.2          # backing speed, m/s (0.3 - 2)
turn_degrees = 150   # a turn of this many degrees ...
turn_metres = 12     # ... within this many metres cannot be driven
look_ahead = 25      # how far ahead of the bus it is looked for, m
max_distance = 60    # the furthest a bus backs, m
margin = 1           # how far short of the fork it stops, m
ignore_stops =       # stop object ids never backed out from, comma separated
```

The file is read when the map loads. Vehicles with coupled parts (articulated, trailers)
and random road traffic do not back out.
