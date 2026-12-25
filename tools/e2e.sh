#!/usr/bin/env bash
# In-game check for XNet slice 1: one item channel moving items from the chest
# behind one connector to the chest behind another, through the controller and a
# cable run, at the jar's own rate.
#
# The End arena (stone floor at y=99, everything at y=100): an empty level keeps
# ambient item entities out of the container counts.
#
#  A  chest (0) - connector (1) - cable (2) - cable (3) - connector (4) - chest (5),
#     controller at (1,100,1) touching connector (1,100,0) — upstream's rule: a
#     controller owns the network of a *connector* it touches. Channel 0 is an
#     item channel with connector (1) west = extract and connector (4) east =
#     insert. 20 stone move one item per 10-tick operation (the jar's default:
#     `ItemConnectorSettings.speed = 2`, the screen's 10 ticks).
#  A2 `/xnet speed … 40` slows the same extractor to one item per 40 ticks.
#  A3 a whitelist filter that names dirt moves nothing; clearing it moves again;
#     a blacklist naming stone moves nothing either.
#  B  chest (7) - connector (8) - cable (9) - connector (10) - chest (11), NO
#     controller: nothing moves (control: a cable with no controller is inert).
#  B2 chest (13) - connector (14) - cable (15) - cable (16) - connector (17) -
#     chest (18) with the controller at (15,100,1) touching only a *cable*:
#     nothing moves (control: upstream's `findNeighbourConnector` wants a
#     connector, so this controller has no network at all).
#  C  chest (23) - connector (24) - cable (25) - cable (26) - connector (27) -
#     chest (28, full of dirt): nothing moves and the source keeps its items
#     (control: a refused item stays in its slot).
#  G  the controller's FE buffer and the jar's cost (slice 3): a fresh
#     controller charged to a known 600 FE (through its energy capability,
#     `/xnet charge`), one enabled item channel, and the buffer drop over a
#     tick-stamped window equals ticks*1 + paid-operations*2 exactly
#     (`Config.java:128-133`, `TileEntityController.java:297-301,316-326`,
#     `ItemChannelSettings.java:304-316`); drained to 0 the channel stops
#     and the source keeps its stone; a 500 FE recharge resumes movement.
#  H  the energy channel (0.2.5): a charged fluxnetworks storage (the
#     sibling's ENERGY-extract surface, read-only) beside an extractor
#     connector and an empty storage behind an inserter, in the two-native
#     game (xnet + fluxnetworks compiled together; rftoolsbase content as
#     --dev-mod for P). At 100 FE/tick both ends, a 150 FE controller
#     window pays exactly 50 energy ticks (1 channel + 2 operation per
#     tick, `EnergyChannelSettings.java:84`), the source loses and the
#     sink gains exactly 100 FE per paid tick, and the controller buffer
#     moves only by its costs (the G formula). Drained to 0 the sink
#     stops; recharging the source through its ENERGY capability resumes
#     movement. H0 is the gate in game: an extractor on a charged xnet
#     controller (receive-only, `max_extract` 0) moves nothing.
#  Q  the fluid channel (0.2.6): two industrialforegoing animal ranchers
#     (the named pair, read-only: one 8,000 mB tank answering FLUIDS
#     extract+insert on every face, seeded to a known mB by its own
#     `/industrialforegoing milk` command and read back parsed by its
#     `capability ... mB` readout) behind an extractor and an inserter,
#     in the three-native game (xnet + fluxnetworks + industrialforegoing;
#     rftoolsbase content as --dev-mod for P). At the jar defaults
#     (1,000 mB per operation, one operation every 20 ticks), an 88 FE
#     controller window pays exactly 4 due operations (80 paid ticks x 1
#     FE + 4 operations x 2 FE, `FluidChannelSettings.java:139-145`), the
#     source loses and the sink gains exactly 1,000 mB per paid
#     operation, and the controller buffer moves only by its costs.
#     A 250 mB seed drains exactly and stops; reseeding resumes exactly.
#  R  the logic channel (0.2.7): an RS sensor thresholds the signal behind
#     its connector to a boolean and a DIRECT output emits its configured
#     `redstoneOut` or 0 (`LogicChannelSettings.java:84-135`,
#     `RSSensor.java:177-180`, `RSOutput.java:28,220`) — the pair is
#     integrateddynamics, read-only (a Variable Store seeds a known level
#     exact into its cable network, whose writer emits it; a reader cable
#     samples the sink connector's signal back into its channel value,
#     read parsed by its `info`). The game must be the four-native build
#     carrying xnet + fluxnetworks + industrialforegoing +
#     integrateddynamics. Above the gt 5 threshold the sink parses exactly
#     the configured 7 (never the source 12), the buffer drops only 1 FE
#     per tick with the paid-operation counter unmoved; below threshold
#     the sink falls to 0; restoring resumes.
#  V  the advanced connector (0.2.8): an advanced extractor at the
#     advanced list head (5 ticks, `ADVANCED_SPEEDS`) against a normal
#     extractor whose request for 5 clamps to its list head (10 ticks,
#     `SPEEDS`) — frozen windows move exactly 20 vs 10 stone; the advanced
#     connector's own FE buffer (`Config.maxRfAdvancedConnector` =
#     500,000) charges to exactly capacity parsed and refuses one more FE.
#     H/Q pair legs are sibling-pin-gated: they run only when their sibling
#     registers in this game, else they print BLOCKED(parent-pin).
#  W  the cable colours (0.2.9): a red network and a blue network whose
#     cables touch each other stay two networks (upstream's blob rule
#     joins only equal colours, `ChunkBlob.java:260`); each controller
#     inherits its colour from the connector it touches. Frozen windows
#     move exactly 10 stone in each colour's own sink and none across.
#  X  the remaining colours (0.2.10): yellow touches blue and green
#     touches red with the same frozen-window exactness, and a routing
#     run touching blue inherits only `colour routing` (its network line
#     lists only routing positions; no routing movement is claimed
#     without routers). SELFTEST=colours2 inverts the yellow window.
#  Y  the advanced colours (0.2.11): an advanced yellow extractor
#     touching blue moves exactly 20 in a frozen window at the 5-tick
#     floor (blue sink 0) and its buffer holds exactly 500000/500000 FE;
#     an advanced routing run inherits only `colour routing`.
#     SELFTEST=advancedcolours inverts the advanced yellow window.
#  Z  routers (0.2.12): a routing network whose router publishes blue
#     bridges to the blue sink (exactly 10 through routing, red sink
#     0); switching the published colour to red moves the next window
#     to the red sink exactly. SELFTEST=routers inverts the first
#     routed window. Wireless routers stay a stated gap there.
#  AA wireless routers (0.2.13): blue published wirelessly (tier-1
#     antenna stacks, no wired router on blue or red) bridges the
#     routing network to the blue sink exactly 10 with red 0; switching
#     the routing-side wireless publication to red follows exactly.
#     SELFTEST=wireless inverts the first wireless window.
#  AA2 the wireless router's FE buffer (0.2.51): upstream pays
#     Config.wirelessRouterRfPerChannel (20 FE at tier 1, 50 at tier 2,
#     200 with a dish) from the router's own 100,000 FE buffer every
#     10-tick publish cycle. A fresh router holds none, so the same
#     frozen controller window moves nothing; /xnet charge fills the
#     buffer (info reads energy <n>/100000 FE) and the window then moves
#     exactly 10. SELFTEST=wirelesscost inverts the empty-buffer window.
#  AB facades (0.2.14): a cable fitted with a facade still routes its
#     colour exactly 10 (mimic saved, rendering not modelled).
#  AC redstone proxy (0.2.14): a proxy set to level 7 lights its lamp
#     exactly while a stone-differential lamp stays dark; cleared, 0.
#     SELFTEST=facades inverts the facade window.
#  AD controller screen (0.2.15): opening the controller lists its
#     channel kinds parsed per slot; one click cycles channel 0 to
#     energy (info shows exactly that, menu redraws), screenshot
#     read-opened for vision. SELFTEST=screens inverts the click.
#  AE connector screen (0.2.16): right-clicking a connector lists its
#     six sides by their saved enabled mask; one click toggles the west
#     side (redraw + block state + info sides line), a second restores it.
#     SELFTEST=connector-screen inverts the toggle click.
#  AF connector name (0.2.17): /xnet name sets a connector's saved name
#     (upstream's GuiConnector text field stands in for by command: the
#     pin's server-built menu carries clicks only), info reads it back,
#     a second connector stays unnamed, `-` clears it, and D proves the
#     set name survives the relaunch. SELFTEST=name inverts the readback.
#  AG advanced connector rate ceilings (0.2.18): an energy entry on an
#     advanced connector starts at 100,000 FE/tick (the jar's
#     maxRfRateAdvanced; a normal connector starts at 10,000) and a
#     150 FE window moves exactly 100,000 FE a paid tick from a herculean
#     flux storage; replacing the extractor with a normal connector clamps
#     the same request to 10,000 and the same window moves a tenth.
#     SELFTEST=advancedrate inverts the advanced window's FE delta.
#  AH the same ceilings for fluid on the same pattern: an advanced fluid
#     connector takes a 5,000 mB rate (the jar's maxFluidRateAdvanced) and
#     one due operation moves exactly 5,000 mB from a seeded rancher tank;
#     a normal connector clamps the request to 1,000 and moves 1,000.
#     (The jar's fluid default stays 1,000 on both kinds:
#     FluidConnectorSettings.getRate has no advanced branch.)
#  AI the advanced connector's access side (0.2.21): upstream's
#     `getAccessSide` reaches `getFacing()` for an advanced connector (its
#     entry side, absent a GUI facing override) and the opposite face for a
#     normal one. The fixture is a furnace, whose top face reaches only its
#     input slot and whose bottom face the output and fuel slots: the
#     advanced extractor moves the input item from its entry side and 0 of
#     the output item, while the same entry on a normal connector moves the
#     output item and 0 of the input. SELFTEST=accessside inverts it.
#  AJ the advanced inserter's access side (the destination call site,
#     `ItemChannelSettings.java:349`): the same furnace fixture, now fed by
#     the connector. The advanced inserter below the furnace, entry side
#     `up`, delivers into the top face's input slot and 0 into the bottom
#     face's output/fuel slots, which keep their seeded items; the same
#     entry on a normal connector reaches the bottom face, whose slots
#     refuse the item, so nothing leaves the source.
#     SELFTEST=accessside-insert inverts the refused-side assertion.
#  AK the energy connector's minmax stock level (0.2.22): upstream's energy
#     minmax is a disable gate, not a clamp (`EnergyChannelSettings.java:
#     117-123,184-190`; the tooltip reads "Disable ... if energy is too
#     low/high"): an inserter stocks its destination to the count and is
#     then disabled (minmax 500 stops the sink at exactly 500 FE with the
#     source down exactly 500, and a second paid window moves nothing),
#     while an extractor whose source is under its count moves 0 FE in a
#     window that still pays its tick. Clearing the level resumes both
#     (the differential in the same run). The energy connector has no
#     filter at all (`EnergyConnectorSettings.java:114-127` offers mode,
#     priority, rate and minmax), so `/xnet filter` refuses on it rather
#     than editing another kind's entry: `not in the jar`, nothing to port.
#     SELFTEST=energyminmax inverts the stocked-sink assertion.
#  AL the logic channel's energy sensor (0.2.23): a sensor in the jar's
#     ENERGY mode (`xnet.enum.logic.sensormode.energy`, "Scans the amount of
#     energy in connected block"; `RSSensor.java:171-175`) reads the FE
#     stored behind its connector through the ENERGY capability
#     (`EnergyChannelSettings.java:204-219`) and thresholds it with the same
#     operator/amount as the RS mode. A flux storage holds a known FE: over
#     the threshold the DIRECT output drives its configured level, parsed
#     back from an integrateddynamics reader cable; raising the threshold
#     above the stored amount drops the output to 0. SELFTEST=logicsenergy
#     inverts the driven-level assertion.
#  AM the logic channel's item sensor (0.2.24): a sensor in the jar's ITEM
#     mode (`RSSensor.java:149-160`) counts the stacks in the chest behind
#     its connector (`countItem` `:204-226`) through its ghost-slot filter
#     (`:44,154-160`) and thresholds the count like the RS mode. A chest of
#     10 stone: over the threshold the DIRECT output drives its configured
#     level (parsed from the reader cable), above the count it drops to 0,
#     and a dirt filter counts 0 while clearing it counts the stone again.
#     SELFTEST=logicsitem inverts the driven-level assertion.
#  AN the logic channel's fluid sensor (0.2.24): the same fixture over a
#     rancher tank seeded to a known 4,000 mB (`RSSensor.java:162-170`,
#     `countFluid` `:228-255`): over the threshold the output drives 7,
#     above the tank 0, and a water filter counts 0 against the milk.
#     SELFTEST=logicsfluid inverts the driven-level assertion.
#  AO the logic channel's colour bits and boolean filters (0.2.25): a true
#     sensor sets the bit of its output colour (`LogicChannelSettings.java:
#     104-111`), and an output reads the two channel colours it names and
#     combines them through its LogicFilter (`RSOutput.java:25-28`,
#     `LogicOperations.java:8-17,75-102`). A redstone block behind the
#     sensor keeps the red bit set: DIRECT on input1 red drives the
#     configured 7, INVERTED drives 0, and the two-input filters answer from
#     both bits (AND 0 with the second channel unset, OR 7; both set: AND 7,
#     XOR 0), all parsed from the reader cable. An input on an unset colour
#     reads 0 - the bit is per colour. SELFTEST=logicfilter inverts the
#     INVERTED window (it runs DIRECT there, so the demanded 0 is observed 7).
#  AP the logic channel's stateful filters and impulse modifier (0.2.26):
#     LATCH toggles on each rising edge of its input bit and holds its answer
#     across the falling edge (`LogicOperations.java:41-49`); COUNTER with
#     holder 2 pulses on every second rising edge and TIMER pulses on the
#     holder's tick schedule (`:51-73`), their one-tick pulses caught by a
#     dropper moving one stone into a chest; the impulse keeps a stateless
#     filter's answer up for its duration after the input falls (`:75-102`).
#     SELFTEST=logicstate inverts the latch's hold (it demands the chest count a
#     second fire after the falling edge).
#  AQ the shared redstone gate of every channel kind (0.2.27): ON opens only
#     while the entry's connector receives redstone power, OFF only while it
#     does not, PULSE once per rising edge, IGNORED always; the output's
#     configured 7 is counted through the dropper chest. SELFTEST=redstonegate
#     demands a fire from the closed gate, which must FAIL.
#  AR the item channel's extract-mode slot cursor (0.2.28): FIRST starts every
#     operation at slot 0 (the second source slot stays full), ORDER starts at
#     the cursor the last operation left so both slots drain, RND picks a
#     random non-empty slot so both drain over a window; each read from the
#     source chest's slots and the destination count. SELFTEST=extractmode
#     demands that ORDER left the second slot untouched, which must FAIL.
#  AS the item filter's matching toggles (0.2.29, upstream's `ItemFilterCache`
#     behind `ItemConnectorSettings.getMatcher`): with tags matching off a
#     filter naming oak planks drains only oak; with it on it also drains
#     birch (same #minecraft:planks) while stone stays. A damaged pickaxe is
#     taken by a plain filter but refused with metadata matching on (its
#     damage differs) and with NBT matching on (its components differ), while
#     a fresh pickaxe passes. SELFTEST=filtermode demands that the tags filter
#     left birch untouched, which must FAIL.
#  AT the item channel's indexed filter (0.2.30, upstream's
#     `ItemConnectorSettings.getIndexFilterMatcher` over the controller's
#     `getIndexedFilter` slots): an entry set to index 1 drains the item the
#     controller's slot 1 names while its own filter list is empty, index 2
#     drains the other item, a non-empty entry filter is ORed with the index
#     (each item still moves), and an index whose slot is empty matches
#     nothing. Every count is read from the destination chest.
#     SELFTEST=filterindex demands the indexed filter drained no stone, which
#     must FAIL.
#  D  a relaunch keeps the channel, its sides, its rate, its stack mode and its
#     distribution mode with the controller.
#  F  how much one operation carries and where it goes (slice 2, `StackMode` +
#     `count` + `ChannelMode`):
#     F1 stack mode moves the whole slot (20 stone) in one operation, where single
#        moves one;
#     F2 count mode with amount 16 moves about 16 an operation (single: about 1);
#     F3 a stock count on the inserter stops it at 5 and leaves the surplus in the
#        source;
#     F4 a count on the extractor keeps 5 in the source and moves the other 15;
#     F5 round robin uses both inserters, while priority fills one and starves the
#        other (the differential, in the same run);
#     F6 an unknown stack mode is refused and changes nothing.
#  P  the carried content, as the parity rule (2026-11-20) requires: every id is
#     give-able and the block items place, every recipe crafts with its declared id
#     and count in a real crafting table with its ingredients consumed, every loot
#     table drops what it declares, and the vanilla block tag matches at runtime.
#     The controller recipe centres on `rftoolsbase:machine_frame`, so this leg runs
#     in a two-package game: the parent package's content half (a scratch copy with
#     `[native]` stripped; the rftoolsbase tree is read-only) loads as a second
#     `--dev-mod` on every launch, and the controller crafts x1 with every
#     ingredient consumed, while the same pattern with a stone centre crafts
#     nothing. When no parent package is provisioned (the hosted single-repo
#     workspace carries no sibling ports) the controller leg is skipped and says
#     so; every other recipe is self-contained. The blue items place their blocks at pin 11cd443 (the item names
#     its `block`; a plain paper item places nothing as the differential).
#  E  one package: the delivered `xnet.hmod` (the SDK format) carries the content
#     under `assets/` and `data/` and the code under `src/`, and the launcher built
#     it into the game — xnet itself needs no second content file (the parent
#     content copy above is the harness's, not the package's).
#
# The SDK format: a native package is compiled into the client by the launcher
# (`horizon-launcher native-build <port> --instance <i> --trust-native-code`), so
# this scenario needs that game: `GAME=<launcher-built horizon-client>
# tools/e2e.sh`. There is no `--dev-mod` and no `.hnmod` any more, and nothing is
# written to `.horizon-cache`.
#
# SELFTEST=1 flips A's first assertion (the target must still be empty), so the
# scenario must FAIL; that proves the check can fail. SELFTEST=amount runs F1 with
# the stack mode left at its default, so its assertion must FAIL too: that is the
# counterfactual for slice 2's in-game assertion. SELFTEST=controller runs the
# controller craft leg requiring that nothing crafts, so it must FAIL naming the
# observed `xnet:controller` result: the counterfactual for the recut slice.
# SELFTEST=energy inverts G's exact buffer-drop assertion, so it must FAIL
# naming the observed drop. SELFTEST=energychannel inverts H's moved-FE
# assertion, so it must FAIL naming the observed delta. SELFTEST=fluidchannel
# inverts Q's moved-mB assertion, so it must FAIL naming the observed delta.
# SELFTEST=logicchannel inverts R's sink-level assertion, so it must FAIL
# naming the observed sink parsed level. SELFTEST=advanced inverts V's
# advanced moved-count assertion, so it must FAIL naming the observed count.
# SELFTEST=colours inverts W's wrong-colour count assertion, so it must FAIL
# naming the stone count observed in the blue sink during the red window.
# SELFTEST=colours2 inverts X's yellow-window wrong-colour count, so it must
# FAIL naming the stone count observed in the blue sink during that window.
# SELFTEST=advancedcolours inverts Y's advanced yellow moved count, so it must
# FAIL naming the stone count observed in the yellow sink in that window.
# SELFTEST=routers inverts Z's first routed window, so it must FAIL naming
# the stone counts observed in the blue and red sinks in that window.
# SELFTEST=wireless inverts AA's first wireless window, so it must FAIL
# naming the stone counts observed in the blue and red sinks there.
# SELFTEST=wirelessowner inverts AA's guest window, so it must FAIL naming
# the stone count the guest-owned router could not move.
# SELFTEST=wirelesscost inverts AA2's empty-buffer window, so it must FAIL
# naming the stone count an unfunded wireless publication still moved.
# SELFTEST=facades inverts AB's facade window, so it must FAIL naming the
# stone counts observed in the blue and red sinks in that window.
# SELFTEST=screens inverts AD's screen click, so it must FAIL naming the
# slot item observed after the click.
# SELFTEST=connector-screen inverts AE's toggle click, so it must FAIL
# naming the slot item and arm state observed after the click.
# SELFTEST=name inverts AF's name readback, so it must FAIL naming the
# info line observed after /xnet name.
# SELFTEST=advancedrate inverts AG's advanced energy moved-FE assertion, so
# it must FAIL naming the observed FE delta.
# SELFTEST=fluidroundrobin inverts Q3's even fluid split, so it must FAIL
# naming the mB each of the two sinks gained.
# SELFTEST=fluidfilter inverts Q4c's kept-amount assertion, so it must FAIL
# naming the mB the minmax left in the source.
# SELFTEST=accessside inverts AI's refused-side assertion, so it must FAIL
# naming the items the advanced extractor moved from each face.
# SELFTEST=accessside-insert inverts AJ's refused-side assertion, so it must
# FAIL naming the emerald the advanced inserter delivered to the input and
# to the refused opposite-face slots.
# SELFTEST=energyminmax inverts AK's stocked-sink assertion, so it must FAIL
# naming the FE the minmax left in the sink and in the source.
# SELFTEST=logicsenergy inverts AL's driven-level assertion, so it must FAIL
# naming the level the energy sensor drove and the FE its storage held.
# SELFTEST=logicsitem inverts AM's driven-level assertion, so it must FAIL
# naming the level the item sensor drove and the stone its chest held.
# SELFTEST=logicsfluid inverts AN's driven-level assertion, so it must FAIL
# naming the level the fluid sensor drove and the mB its tank held.
# SELFTEST=logicfilter inverts AO's INVERTED window: the window runs DIRECT
# instead, so the demanded 0 is observed as the configured 7 and it must FAIL
# naming the level the output drove.
# SELFTEST=logicstate inverts AP's latch hold: it demands the chest count a
# second fire after the falling edge, where the held latch fires none.
# SELFTEST=redstonegate inverts AQ's closed-gate assertion: it demands a fire
# while the gate is closed, so it must FAIL.
# SELFTEST=extractmode inverts AR's ORDER assertion: it demands the second
# source slot untouched after the ORDER window, so it must FAIL.
# SELFTEST=filtermode inverts AS's tags assertion: it demands that the tags
# filter left birch planks untouched, so it must FAIL.
# SELFTEST=filterindex inverts AT's indexed-filter assertion: it demands that
# the index-1 filter drained no stone, so it must FAIL.
# SELFTEST=colourmask inverts AU's first colour-mask assertion: it demands that
# the red-masked inserter moved no stone while the controller's mask was red,
# so it must FAIL.
# SELFTEST=connectorside inverts AV's disabled-side assertion: it demands that
# the disabled connector side accepted a new entry, so it must FAIL.
#  AU the connector colour mask (0.2.31, upstream's `context.matchColor`, the
#     other half of `checkRedstone`): `TileEntityController.matchColor:261-264`
#     tests an entry's four colour bits against the controller's derived
#     `CONTROLLER_DATA.colors` (`(colors & colorMask) == colorMask`). The
#     controller's mask is the OR of the enabled channels' `getColors()`
#     (`:295-307`), which only the logic channel fills (its true sensors'
#     output colours, `LogicChannelSettings.java:104-111`). Two inserters on the
#     A fixture demand red and blue: with the sensor's colour red only the red
#     one receives, with it blue only the blue one does, each counted from its
#     own destination chest.
#  AV the connector's enabled sides (0.2.32, upstream's `ConnectorData.enabled`,
#     six bits, `EMPTY = 0x3f` all on): `/xnet side` (the GUI's direction
#     toggle, `ConnectorTileEntity.CMD_ENABLE`) switches one bit and the arm
#     follows; upstream gates `isConnectable` on the mask (`ConnectorBlock.java:
#     237-252`), which the controller screen lists connected blocks through
#     (`TileEntityController.getConnectedBlockPositions:462-478`), so an entry
#     cannot be created on a disabled side. An entry that already exists keeps
#     ticking (the channel resolves the neighbour's capability itself,
#     `ItemChannelSettings.getItemHandlerAt:541-544`) - the differential that
#     shows the mask is a connection permission, not a tick gate. The mask is
#     saved on the connector's block entity: D reads it back after a relaunch.
#     SELFTEST=connectorside demands the disabled side accepted the entry, so
#     it must FAIL.
#  AW a channel's own enabled toggle (0.2.33, upstream's `ChannelInfo.enabled`):
#     the controller saves one boolean per channel (`ChannelInfo.java:52,63,
#     113`) and `TileEntityController.tickServer:290-300` skips a disabled
#     channel *before* paying its 1 FE tick cost and ticking it. The A fixture
#     proves both halves: while disabled the destination count, the source and
#     the paid-operation counter stay put; re-enabled it moves again. The
#     readout still lists the channel and its connectors while it is disabled
#     (upstream's `findChannelInfo` lists every non-empty channel and only
#     passes the flag to the screen).
#  AX a channel's own name (0.2.34, upstream's `ChannelInfo.channelName`): the
#     controller saves a free-text name per channel (`ChannelInfo.java:51`,
#     the codec's optional `name` field) and the readout shows it; the A
#     fixture names channel 0, the suffix reads back, `-` clears it, a second
#     channel stays unnamed, and D reads the name after the relaunch. The
#     screen's text field is gap 3, so `/xnet channel <pos> <channel> name
#     <text>` is the port's stand-in.
#  AY the controller's error state (0.2.35, upstream's `TileEntityController`
#     ERROR block property): a controller whose blob carries a second network
#     provider shows error=true and stops before power and channels, while one
#     controller alone runs; a second controller wired into the same run sets
#     it on both, and removing it clears the state and resumes the tick.
#  AZ the controller's facing state (0.2.36, upstream's `BlockStateProperties
#     .FACING` on the controller, set by `BaseBlock.getStateForPlacement` from
#     `OrientationTools.getFacingFromEntity`): the block faces the opposite of
#     the placer's horizontal look, so a placement from the south reads
#     facing=south and one from the east reads facing=east; the two frames from
#     the two sides show the front texture on the face each placement turned it
#     to. The near-vertical override needs the placer's eye position, which the
#     pin's placement context does not carry (recorded limit).
# SELFTEST=channelenabled inverts AW's disabled-channel assertion: it demands
# that the disabled channel still moved stone, so it must FAIL.
# SELFTEST=channelname inverts AX's named readback: it demands the readback
# after /xnet channel name, so it must FAIL naming the observed line.
# SELFTEST=controllererror inverts AY's frozen window: it demands movement
# while the error is shown, so it must FAIL.
# SELFTEST=controllerfacing inverts AZ's readback: it demands the facing the
# south placement produced, so it must FAIL naming the observed state.
# SELFTEST=screentoggle inverts BA's disabled readback: it demands the channel
# still read enabled after the right click, so it must FAIL naming the line.
#  BB the controller screen's distribution-mode switch (0.2.38, upstream's
#     `ChannelMode` drawn in the channel editor's settings panel): a shift
#     click (ClickType QUICK_MOVE, mode 1) on the channel's slot flips
#     PRIORITY/ROUNDROBIN through the same saved channel `/xnet mode` edits.
#     On the A fixture with a second inserter, round robin feeds both sinks in
#     one window and priority fills one; the readback names the mode each time.
# SELFTEST=screenmode inverts BB's first readback: it demands the channel
# still read priority after the shift click, so it must FAIL naming the line.
#  BC the controller screen's filter ghost slots (0.2.39, upstream's
#     `ItemConnectorSettings.createGui` 18-slot ghost filter grid per
#     connector side): the reduced menu's second row carries one filter slot
#     per channel; a click with an item on the cursor or in the main hand
#     writes that item on every item side of the channel and a click without
#     one (or a right click) empties them. With dirt held, channel 0's filter
#     blocks the channel while the source keeps its stone; the right-click
#     clear resumes the movement. The held item is the source because a
#     screen close returns the cursor stack to the inventory, so a carried
#     stack cannot reach a menu opened afterwards (measured).
# SELFTEST=screenfilter inverts BC's blocked window: it demands that the
# filtered channel moved stone, so it must FAIL naming the observed count.
# BD copies channel 0 (used) with a shift-right click and pastes it onto
# channel 1 (unused): channel 1 reads back with channel 0's kind, mode and
# connector lines and starts disabled, as upstream's paste does.
# SELFTEST=screenpaste inverts BD's pasted readback: it demands that
# channel 1's connector lines differ from channel 0's, so it must FAIL
# naming the readback.
# BE middle-clicks channel 0's slot in the controller screen: upstream's
# remove "x" on a used channel sets it back to none, so it stops listing,
# nothing moves over 100 ticks, and a channel cycled back to item starts
# with no connector sides (its entries were dropped, not left in the save).
# SELFTEST=screenremove inverts BE's readback: it demands that channel 0
# still lists its connector lines, so it must FAIL naming the readback.
# BF the controller screen's indexed filter ghost slots (0.2.42, upstream's
#     `FILTER_SLOTS` filter-module slots, the FLT cards): the menu's third
#     row carries the four slots; a click with an item writes it into that
#     slot's indexed filter and a right click clears it, and an entry whose
#     `filterindex` names the slot matches only what it holds. With entry
#     index 1 and stone in slot 0 the destination fills; dirt in slot 0
#     blocks the stone while the source keeps it.
# SELFTEST=screenindex inverts BF's filled-slot readback: it demands the slot
# read something else than the clicked stone, so it must FAIL.
# BG shift-clicks channel 0's filter ghost slot in the controller screen:
# upstream's item connector editor draws the entry's filterIndex choice
# (Off/1/2/3/4) beside the filter grid, so one click moves every entry from
# Off to 1 (indexed slot 0 holds stone: stone drains), a second to 2 (slot 1
# holds dirt: only dirt moves and the stone stays).
# SELFTEST=screenentryindex inverts BG's idx readback: it demands that an
# entry not read idx 2 after the second shift click, so it must FAIL.
# BH shift-right-clicks channel 0's filter ghost slot in the controller
# screen: upstream's ghost slot empties when it is clicked without a carried
# stack, so the shown filter entry leaves every item side's list (the settings
# drop their cached matcher and rebuild it from what remains). The west
# extractor filters stone and dirt, so after one click only dirt may move and
# the stone must stay; after a second click the stone moves again.
# SELFTEST=screenfilterdrop inverts BH's slot readback: it demands the slot
# still show the dropped stone, so it must FAIL.
# BI middle-clicks channel 0's filter ghost slot in the controller screen:
# upstream's item connector editor draws the TAG_BLACKLIST toggle beside its
# filter grid and `update` stores it and drops the cached matcher, so the
# click flips every item side's whitelist into a blacklist. The west extractor
# filters stone: before the click stone moves; after it the stone stays while
# dirt moves.
# SELFTEST=screenblacklist inverts BI's west-entry readback: it demands the
# entry not read a blacklist for stone after the middle click, so it must FAIL.
#  BJ the connector screen's per-side filter ghost slot (0.2.46, upstream's
#     per-side item editor `ItemConnectorSettings.createGui` and `update`'s
#     TAG_FLT write): the connector menu's second row has one filter slot per
#     side; a click with dirt held writes dirt on the west entry, the stone in
#     the source stays while the dirt moves; a right click clears it and the
#     stone moves again.
# SELFTEST=connectorfilter inverts BJ's west-entry readback: it demands the
# entry still filter the dirt after the click, so it must FAIL.
#  BK the connector screen's per-side mode switch (0.2.47, upstream's TAG_MODE
#     INS/EXT choice `ItemConnectorSettings.createGui:181`, stored by
#     `update:314`): a shift-left click on the first row's west side slot flips
#     the west entry from extract to insert, so the stone stays in the source;
#     the east connector's own screen flipped the same way takes the extract
#     role and the chest behind the west side receives. A second click on west
#     restores the extractor and the stone moves again.
# SELFTEST=connectormode inverts BK's west-entry readback: it demands the
# entry not read insert after the shift click, so it must FAIL.
#  BL the connector screen's per-side priority widget (0.2.48, upstream's
#     TAG_PRIORITY integer field `ItemConnectorSettings.createGui:191`,
#     stored by `update:326`; the channel re-sorts its inserters by priority
#     on every operation, `ItemChannelSettings.updateCache:480`): with the
#     west extractor and two stone-accepting inserter sides (east 4,100,0
#     and south 3,100,1), one shift-right click on east's side slot cycles
#     its priority 0 -> 1, so the east chest takes every stone while the
#     south stays empty; nine more clicks wrap it back to 0 and, at equal
#     priority, the south side (which sorts first) takes the next window.
# SELFTEST=connectorpriority inverts BL's east-entry readback: it demands the
# entry not read priority 1 after the click, so it must FAIL.
#
# The leg launches `--offscreen` (not `--headless`): the crafting phase's
# `click-slot` needs a renderer.
#
# Every mod command is typed with `ctl chat "/cmd"` because `ctl command` runs
# the console path and bypasses the native command hook.
set -euo pipefail
export LC_ALL=C

CLONE=${CLONE:-$PWD}
PORT=${PORT:-$CLONE}
CTL=${CTL:-$CLONE/ports/_shared/bin/horizon-ee172b7/horizon-ctl}
GAME=${GAME:-}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.4.1}}
SOCK=${SOCK:-/tmp/opencode/xnet-e2e.sock}
SELFTEST=${SELFTEST:-0}
export SELFTEST
KEEP=${KEEP:-0}
WORLD=XNetE2E

[ -x "$CTL" ] || { echo "missing horizon-ctl: $CTL" >&2; exit 1; }
[ -n "$GAME" ] || {
    echo "missing GAME: this scenario needs a game the launcher built with the package" >&2
    echo "  horizon-launcher native-build $PORT --instance <i> --trust-native-code" >&2
    exit 1
}
[ -x "$GAME" ] || { echo "missing horizon-client: $GAME" >&2; exit 1; }
[ -d "$RES/assets" ] || { echo "missing prepared resources: $RES" >&2; exit 1; }


SCRATCH=$(mktemp -d /tmp/opencode/xnet-home.XXXXXX)
export HORIZON_HOME=$SCRATCH/game
export HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data
export XDG_CONFIG_HOME=$SCRATCH/config
export HORIZON_NO_AUDIO=1
mkdir -p "$(dirname "$SOCK")" "$XDG_CONFIG_HOME"
rm -f "$SOCK"

# Two-package game: the parent package's CONTENT half loads as a second
# --dev-mod on every launch. The shipped rftoolsbase.hmod is a native package,
# so unpack a scratch copy holding only assets/+data/ with the [native] table
# stripped from the copy's manifest (the rftoolsbase tree is read-only and never
# edited; the shipped .hmod itself is refused as a dev-mod — the rftoolspower
# slice 18 precedent). rftoolsbase:machine_frame is a plain data item, so its
# content registration is the surface the controller recipe binds to. The
# parent sha is logged here once per run so a mid-slice parent change is visible.
PARENT_PKG=$CLONE/ports/rftoolsbase/rftoolsbase.hmod
PARENT_HMOD=$SCRATCH/rftoolsbase-content.hmod
PARENT_OK=0
PARENT_SHIM=0
if [ -f "$PARENT_PKG" ]; then
    PARENT_OK=1
    python3 - "$PARENT_PKG" "$PARENT_HMOD" <<'PY'
import re, sys, zipfile
src, dst = sys.argv[1], sys.argv[2]
zin = zipfile.ZipFile(src)
man = zin.read("horizon-mod.toml").decode()
man = re.sub(r"(?ms)^\[native\].*?(?=^\[|\Z)", "", man)
assert not re.search(r"(?m)^\[native\]", man), "parent manifest strip failed"
with zipfile.ZipFile(dst, "w", zipfile.ZIP_DEFLATED) as zout:
    zout.writestr("horizon-mod.toml", man)
    for n in zin.namelist():
        if n.startswith(("assets/", "data/")):
            zout.writestr(n, zin.read(n))
PY
    echo "PARENT content copy: $PARENT_HMOD ($(stat -c%s "$PARENT_HMOD") bytes, from $PARENT_PKG sha256=$(sha256sum "$PARENT_PKG" | cut -d' ' -f1))"
else
    # At c666da0 an unknown item in a carried recipe is a fatal load error
    # (crafting::Ingredient::validate_recipe), and four xnet recipes name the
    # parent's rftoolsbase:machine_frame. The single-repo hosted workspace has
    # no sibling ports, so a load-only shim item keeps the game bootable; the
    # controller recipe leg stays skipped (PARENT_OK=0) because a shim frame
    # proves nothing about the parent.
    PARENT_SHIM=1
    python3 - "$PARENT_HMOD" <<'PY'
import json, sys, zipfile
dst = sys.argv[1]
manifest = """id = "rftoolsbase"
name = "RFTools Base (load-only shim)"
version = "0.0.0"
description = \"\"\"A harness-only shim: the one parent item xnet's carried recipes name, so a
single-repo workspace boots at c666da0 where an unknown recipe item is fatal.\"\"\"
authors = ["harness"]
api = "0.2"
side = "both"
capabilities = ["registries"]
"""
item = {"model": {"type": "minecraft:model", "model": "rftoolsbase:item/machine_frame"}}
model = {"parent": "minecraft:item/generated", "textures": {"layer0": "minecraft:item/iron_ingot"}}
# The data-side entry is what registers the item (the real parent's is
# {"template": "minecraft:stick"}); the assets side only draws it.
entry = {"template": "minecraft:stick"}
with zipfile.ZipFile(dst, "w", zipfile.ZIP_DEFLATED) as zout:
    zout.writestr("horizon-mod.toml", manifest)
    zout.writestr("assets/rftoolsbase/items/machine_frame.json", json.dumps(item))
    zout.writestr("assets/rftoolsbase/models/item/machine_frame.json", json.dumps(model))
    zout.writestr("data/rftoolsbase/horizon/item/machine_frame.json", json.dumps(entry))
PY
    echo "PARENT package missing: $PARENT_PKG (the controller recipe leg is skipped; the hosted single-repo workspace carries no sibling ports)"
    echo "PARENT load-only shim: $PARENT_HMOD ($(stat -c%s "$PARENT_HMOD") bytes) declares rftoolsbase:machine_frame so the carried recipes load; it proves nothing about the parent"
fi
export PARENT_SHIM
# The craft check reads this: the controller recipe needs the parent's
# rftoolsbase:machine_frame, so its leg runs only when the parent content is
# loaded (the same shape as the FLUX_OK/IF_OK/ID_OK sibling gates below).
export PARENT_OK

# The energy leg's sibling: fluxnetworks is READ-ONLY. Its storage blocks
# (declared ENERGY buffers with extract, ports/fluxnetworks/src/lib.rs
# buffer_of) are the charged source and empty sink in game H; the game
# must be the two-native build carrying both packages (see the launcher
# exports merged by the slice). Its sha is logged once per run so a
# mid-slice sibling change is visible, as the parent's is.
FLUX_PKG=$CLONE/ports/fluxnetworks/fluxnetworks.hmod
if [ -f "$FLUX_PKG" ]; then
    echo "FLUX sibling package: $FLUX_PKG ($(stat -c%s "$FLUX_PKG") bytes, sha256=$(sha256sum "$FLUX_PKG" | cut -d' ' -f1))"
else
    echo "FLUX sibling package missing: $FLUX_PKG (the energy channel leg will fail its gate)"
fi

# The fluid leg's sibling: industrialforegoing is READ-ONLY. Its animal
# rancher declares one 8,000 mB tank answering FLUIDS extract+insert on
# every face (ports/industrialforegoing/src/animalrancher.rs tanks()),
# seeded to a known mB by `/industrialforegoing milk` and read back by
# `/industrialforegoing info`'s capability amount; the game must be the
# three-native build carrying all three packages. Its sha is logged once
# per run, as the other siblings' are.
IF_PKG=$CLONE/ports/industrialforegoing/industrialforegoing.hmod
if [ -f "$IF_PKG" ]; then
    echo "IF sibling package: $IF_PKG ($(stat -c%s "$IF_PKG") bytes, sha256=$(sha256sum "$IF_PKG" | cut -d' ' -f1))"
else
    echo "IF sibling package missing: $IF_PKG (the fluid channel leg will fail its gate)"
fi

# The logic leg's sibling: integrateddynamics is READ-ONLY. Its Variable
# Store seeds an exact integer level into a touching cable network, whose
# writer part emits it as a signal (the source), and its reader part
# samples the sink connector's signal into the sink cable's channel value
# (the sink); both read back parsed (`info` value / `probe`). The game
# must be the four-native build carrying all four packages. Its sha is
# logged once per run, as the other siblings' are.
ID_PKG=$CLONE/ports/integrateddynamics/integrateddynamics.hmod
if [ -f "$ID_PKG" ]; then
    echo "ID sibling package: $ID_PKG ($(stat -c%s "$ID_PKG") bytes, sha256=$(sha256sum "$ID_PKG" | cut -d' ' -f1))"
else
    echo "ID sibling package missing: $ID_PKG (the logic channel leg will fail its gate)"
fi

ctl() { "$CTL" --socket "$SOCK" "$@"; }
say() { ctl chat "/$1" >/dev/null; }
# fail prints the marker the hosted workflow's inverted leg greps for: the
# generic SELFTEST=1 inversion is "(selftest, must fail)" and a family one
# "(selftest: must fail)". A failure that is not a SELFTEST assertion prints
# none, so a leg that exits for another reason is retried instead of accepted.
fail() {
    local message="$*"
    case "$message" in
        SELFTEST:*)
            if [ "${SELFTEST:-0}" = 1 ]; then
                message="$message (selftest, must fail)"
            else
                message="$message (selftest: must fail)"
            fi
            ;;
    esac
    echo "FAIL: $message" >&2
    ctl logs --lines 8 >&2 || true
    exit 1
}

# count X Y Z ITEM: how many of ITEM the container at X,Y,Z holds.
count() {
    ctl container "$1" "$2" "$3" \
        | jq -r --arg i "$4" '[.slots[] | select(.item == $i) | .count] | add // 0'
}

# slot_count X Y Z SLOT: how many items the container's SLOT holds (0 when
# the slot is empty). The AR leg reads the source chest slot by slot, because
# the extract-mode cursor is only visible in which slot lost items.
slot_count() { # slot_count X Y Z SLOT
    ctl container "$1" "$2" "$3" | jq -r --argjson s "$4" '(.slots[$s].count // 0)'
}

# The `/xnet info` lines for a block, echoed and matched by TEXT.
expect_info() { # expect_info X Y Z TEXT
    say "xnet info $1 $2 $3"
    ctl wait 3 >/dev/null
    lines=$(ctl messages 12 | jq -r '.chat[]' | grep "at $1,$2,$3:" | head -8 || true)
    echo "$lines" | sed 's/^/  /'
    echo "$lines" | grep -q -- "$4" || fail "expected /xnet info to say '$4'"
}

# Charge the controller at X,Y,Z with AMOUNT FE through its energy
# capability (`/xnet charge` inserts in capped transactions) and assert the
# reply moved and stored exactly that (a fresh controller, or one charged
# while no channel is enabled, holds it all: no tick cost can move it).
charge_xnet() { # X Y Z AMOUNT
    say "xnet charge $1 $2 $3 $4"
    ctl wait 2 >/dev/null
    local lines
    lines=$(ctl messages 20 | jq -r '.chat[]' | grep "charged $1,$2,$3 with $4 FE ($4 FE stored)" | head -1)
    echo "  $lines"
    case "$lines" in
        *"charged $1,$2,$3 with $4 FE ($4 FE stored)"*) ;;
        *) fail "charging the controller at $1,$2,$3 did not store $4 FE: $lines" ;;
    esac
}

# Charge a wireless router's own FE buffer through the same /xnet charge
# surface (its declared ENERGY capability). The buffer can already hold a
# remainder from an earlier window, so only the moved amount is asserted here;
# an exact readback is checked with expect_info where the buffer is known.
charge_wireless() { # X Y Z AMOUNT
    say "xnet charge $1 $2 $3 $4"
    ctl wait 2 >/dev/null
    local lines
    lines=$(ctl messages 20 | jq -r '.chat[]' | grep "charged $1,$2,$3 with $4 FE" | head -1)
    echo "  $lines"
    case "$lines" in
        *"charged $1,$2,$3 with $4 FE"*) ;;
        *) fail "charging the wireless router at $1,$2,$3 with $4 FE failed: $lines" ;;
    esac
}

# The controller at X,Y,Z's energy snapshot as "HELD OPS TICK", from the
# /xnet info line that carries all three as of its own read. Chat history
# may hold older readings, so the one with the largest tick wins.
info_energy() { # X Y Z
    say "xnet info $1 $2 $3"
    ctl wait 3 >/dev/null
    ctl messages 40 | jq -r '.chat[]' | grep "at $1,$2,$3: energy" \
        | sed -E 's/.*energy ([0-9]+)\/[0-9]+ FE, ([0-9]+) operation\(s\), tick ([0-9]+).*/\1 \2 \3/' \
        | sort -k3,3nr | head -1
}

# info_energy, failing clearly when the readout did not parse.
snap_energy() { # X Y Z
    local snap
    snap=$(info_energy "$1" "$2" "$3")
    local held ops tick
    read -r held ops tick <<< "$snap"
    case "${held:-}" in
        ''|*[!0-9]*) fail "could not parse the energy readout at $1,$2,$3: $snap" ;;
    esac
    echo "$snap"
}

# The fluxnetworks readout at X,Y,Z as "AMOUNT TICK": its status line
# carries the buffer and the game time (`lib.rs status_line`), so the
# largest tick wins over stale chat history, as snap_energy does.
flux_energy() { # X Y Z
    say "fluxnetworks info $1 $2 $3"
    ctl wait 3 >/dev/null
    ctl messages 40 | jq -r '.chat[]' | grep "at $1,$2,$3:" \
        | sed -E 's/.*: ([0-9]+)\/[0-9]+ FE.*t=([0-9]+).*/\1 \2/' \
        | sort -k2,2nr | head -1
}

# flux_energy, failing clearly when the readout did not parse.
snap_flux() { # X Y Z
    local snap
    snap=$(flux_energy "$1" "$2" "$3")
    local amount tick
    read -r amount tick <<< "$snap"
    case "${amount:-}" in
        ''|*[!0-9]*) fail "could not parse the flux readout at $1,$2,$3: $snap" ;;
    esac
    echo "$snap"
}

# Wait until the controller at X,Y,Z is frozen at a 0 FE buffer: with no
# enabled channel able to pay its tick cost, every readout (its own, and
# the source/sink amounts its channels move) is static, so snapshots read
# at slightly different ticks still describe one state.
drain_frozen() { # X Y Z
    local held ops tick
    for _ in $(seq 1 120); do
        read -r held ops tick <<< "$(snap_energy "$1" "$2" "$3")"
        [ "$held" = 0 ] && return 0
        ctl wait 10 >/dev/null
    done
    fail "the controller at $1,$2,$3 never drained to 0 (still $held FE)"
}

# The industrialforegoing rancher readout at X,Y,Z as "CAP_MB CAP_FLUID
# TICK": its status line carries the declared capability's fluid and
# amount and the game time, so the largest tick wins over stale chat
# history, as snap_flux does.
rancher_fluid() { # X Y Z
    say "industrialforegoing info $1 $2 $3"
    ctl wait 3 >/dev/null
    ctl messages 40 | jq -r '.chat[]' | grep -F "Animal Rancher at [$1, $2, $3]:" \
        | sed -E 's/.*capability ([^ ]+) ([0-9]+) mB,.* t=([0-9]+).*/\2 \1 \3/' \
        | sort -k3,3nr | head -1
}

# rancher_fluid, failing clearly when the readout did not parse.
snap_rancher() { # X Y Z
    local snap
    snap=$(rancher_fluid "$1" "$2" "$3")
    local amount fluid tick
    read -r amount fluid tick <<< "$snap"
    case "${amount:-}" in
        ''|*[!0-9]*) fail "could not parse the rancher readout at $1,$2,$3: $snap" ;;
    esac
    echo "$snap"
}

# The integrateddynamics cable channel value at X,Y,Z, parsed from the
# newest `info` reply (`value {v};`): the sink reader cable's parsed level
# and the source writer cable's channel alike.
id_cable_value() { # X Y Z
    say "integrateddynamics info $1 $2 $3"
    ctl wait 12 >/dev/null
    ctl messages 12 | jq -r '.chat[]' | grep -E "Logic Cable at $1,$2,$3: value" | head -1 \
        | sed -E 's/.*: value ([0-9]+);.*/\1/'
}

# The strongest neighbour signal at X,Y,Z, parsed from the newest `probe`
# reply: the source level reaching the sensor connector.
id_probe() { # X Y Z
    say "integrateddynamics probe $1 $2 $3"
    ctl wait 12 >/dev/null
    ctl messages 12 | jq -r '.chat[]' | grep "neighbour signal" | head -1 \
        | sed -E 's/.*neighbour signal ([0-9]+).*/\1/'
}

# Seed the Variable Store at X,Y,Z with integer VALUE and assert the exact
# stored string parses back (`variable integer:{v}`).
id_variable() { # X Y Z VALUE
    say "integrateddynamics variable $1 $2 $3 integer $4"
    ctl wait 12 >/dev/null
    local line exact
    line=$(ctl messages 12 | jq -r '.chat[]' | grep ': variable ' | head -1)
    exact=$(sed -n 's/.*: variable \([a-z]*:[^ ]*\).*/\1/p' <<<"${line:-}")
    echo "  $line"
    [ "$exact" = "integer:$4" ] || fail "the variable store at $1,$2,$3 did not hold integer:$4 ($exact)"
}

# Move COUNT stone into the source chest and wait for the transfer to finish.
refill() { # refill X Y Z COUNT
    ctl container "$1" "$2" "$3" minecraft:stone "$4" >/dev/null
    ctl wait 4
}

# An empty container: replacing the block gives it a new block entity.
fresh_chest() { # fresh_chest X Z
    block_at "$1" "$2" minecraft:air >/dev/null
    block_at "$1" "$2" minecraft:chest >/dev/null
}

# How many of ITEM the player's inventory holds.
item_count() { # item_count ITEM
    ctl inventory | jq -r --arg i "$1" '.counts[$i] // 0'
}

# Assert the newest chat lines contain TEXT.
expect_chat() { # expect_chat TEXT
    ctl messages 20 | jq -r '.chat[]' | grep -q -- "$1" \
        || fail "expected the game to say '$1'"
}

cleanup() {
    local status=$?
    if [ "$status" -ne 0 ]; then
        # Keep a failure diagnosable from the mirrored log alone: the game's
        # own log lines, the machine's memory and any OOM kill, then the ctl
        # ring buffer while the game still answers.
        echo "---- diagnostics on failure (exit $status) ----" >&2
        for f in "$SCRATCH"/logs/latest.log "$SCRATCH"/game/logs/latest.log; do
            [ -f "$f" ] && { echo "== $f (last 40 lines)" >&2; tail -40 "$f" >&2; }
        done
        free -m >&2 2>/dev/null || true
        (dmesg 2>/dev/null | grep -iE 'killed process|out of memory' | tail -5) >&2 || true
        ctl logs --lines 40 >&2 2>/dev/null || true
        echo "---- end diagnostics ----" >&2
    fi
    ctl quit >/dev/null 2>&1 || true
    sleep 1
    if [ "$KEEP" = 1 ]; then
        echo "kept scratch: $SCRATCH" >&2
    else
        rm -rf "$SCRATCH" 2>/dev/null || true
    fi
    echo "EXIT:$status"
}
trap cleanup EXIT

launch() { # launch [extra args]
    rm -f "$SOCK"
    cd "$SCRATCH"
    local args=(--game "$GAME" --world "$WORLD" --seed 20261105 --creative
                --offscreen --wait --resources "$RES")
    [ -f "$PARENT_HMOD" ] && args+=(--dev-mod "$PARENT_HMOD")
    if [ -f "$PARENT_HMOD" ] && [ "$PARENT_SHIM" = 1 ]; then
        echo "  launch: the launcher built the game with the xnet package in it; the load-only rftoolsbase machine_frame shim is the only --dev-mod" >&2
    elif [ -f "$PARENT_HMOD" ]; then
        echo "  launch: the launcher built the game with the xnet package in it; the parent rftoolsbase content copy is the only --dev-mod" >&2
    else
        echo "  launch: the launcher built the game with the xnet package in it; no parent rftoolsbase content in this workspace" >&2
    fi
    "$CTL" --socket "$SOCK" launch "${args[@]}" "$@" >/dev/null
    ctl wait-ready 120 >/dev/null
    ctl wait 40
}

# A stone floor at y=99 in the End with clear air above, the player on it.
arena() {
    ctl command "execute in minecraft:the_end run tp @s 0.5 100 3.5"
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5
        if [ "$(ctl block 0 99 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the End arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill -8 99 -8 64 99 12 minecraft:stone"
    ctl command "execute in minecraft:the_end run fill -8 100 -8 64 108 12 minecraft:air"
    ctl command "execute in minecraft:the_end run kill @e[type=!player]"
    ctl wait 20
}

block_at() { # block_at X Z BLOCK
    ctl command "execute in minecraft:the_end run setblock $1 100 $2 $3"
}

echo "== launch (The End arena; the launcher built the package into the game) =="
launch
arena

echo "== build the networks =="
# A: chest - connector - cable - cable - connector - chest, controller on the connector.
block_at 0 0 minecraft:chest
block_at 1 0 xnet:connector
block_at 2 0 xnet:netcable
block_at 3 0 xnet:netcable
block_at 4 0 xnet:connector
block_at 5 0 minecraft:chest
block_at 1 1 xnet:controller

# B: the same run with no controller at all.
block_at 7 0 minecraft:chest
block_at 8 0 xnet:connector
block_at 9 0 xnet:netcable
block_at 10 0 xnet:connector
block_at 11 0 minecraft:chest

# B2: a controller that touches only a cable.
block_at 13 0 minecraft:chest
block_at 14 0 xnet:connector
block_at 15 0 xnet:netcable
block_at 16 0 xnet:netcable
block_at 17 0 xnet:connector
block_at 18 0 minecraft:chest
block_at 15 1 xnet:controller

# C: a full destination.
block_at 23 0 minecraft:chest
block_at 24 0 xnet:connector
block_at 25 0 xnet:netcable
block_at 26 0 xnet:netcable
block_at 27 0 xnet:connector
block_at 28 0 minecraft:chest
block_at 24 1 xnet:controller
ctl wait 8

for pos in "1 0" "4 0" "8 0" "10 0" "14 0" "17 0" "24 0" "27 0"; do
    set -- $pos
    state=$(ctl block "$1" 100 "$2" | jq -r '.state // .name // "unknown"')
    case "$state" in
        xnet:connector*) ;;
        *) fail "the connector at $1,100,$2 did not register: $state" ;;
    esac
done
for pos in "1 1" "15 1" "24 1"; do
    set -- $pos
    state=$(ctl block "$1" 100 "$2" | jq -r '.state // .name // "unknown"')
    case "$state" in
        xnet:controller*) ;;
        *) fail "the controller at $1,100,$2 did not register: $state" ;;
    esac
done
cable=$(ctl block 2 100 0 | jq -r '.state // .name // "unknown"')
echo "  cable at 2,100,0: $cable"
case "$cable" in xnet:netcable*) ;; *) fail "the cable did not register: $cable" ;; esac

refill 0 100 0 20
refill 7 100 0 4
refill 13 100 0 4
refill 23 100 0 4
for _ in $(seq 1 27); do ctl container 28 100 0 minecraft:dirt 64 >/dev/null; done
[ "$(ctl container 28 100 0 | jq '[.slots[] | select(. == null)] | length')" = 0 ] \
    || fail "the full target chest is not full"
ctl wait 4

echo "== A: the item channel moves 20 stone at the jar's default rate =="
charge_xnet 1 100 1 100000
say "xnet channel 1 100 1 0 item"
ctl wait 2 >/dev/null
say "xnet connector 1 100 1 0 1 100 0 west ext"
ctl wait 2 >/dev/null
say "xnet connector 1 100 1 0 4 100 0 east ins"
ctl wait 2 >/dev/null
expect_info 1 100 1 "network 1,100,0 2,100,0 3,100,0 4,100,0"
expect_info 1 100 1 "1 channel(s) enabled"
expect_info 1 100 1 "channel 0 item, 2 connector(s)"
expect_info 1 100 1 "1,100,0 west extract, 1 item every 10 ticks, priority 0, filter all"
expect_info 1 100 1 "4,100,0 east insert, 1 item every 10 ticks, priority 0, filter all"
expect_info 1 100 0 "channel 0 1,100,0 west extract"
echo "  source before: $(count 0 100 0 minecraft:stone), target before: $(count 5 100 0 minecraft:stone)"

# 160 ticks at one item per 10 ticks: 16 operations, plus or minus the phase.
before=$(count 5 100 0 minecraft:stone)
ctl wait 160 >/dev/null
after=$(count 5 100 0 minecraft:stone)
moved=$(( after - before ))
echo "  160 ticks moved $moved: source $(count 0 100 0 minecraft:stone), target $after"
if [ "$SELFTEST" = 1 ]; then
    [ "$moved" = 0 ] || fail "SELFTEST: the channel moved $moved stone in 160 ticks, so the check is alive"
else
    [ "$moved" -ge 13 ] || fail "only $moved items in 160 ticks, expected about 16"
    [ "$moved" -le 19 ] || fail "$moved items in 160 ticks: the channel is not one per 10 ticks"
fi
for _ in $(seq 1 120); do
    [ "$(count 5 100 0 minecraft:stone)" = 20 ] && break
    ctl wait 20 >/dev/null
done
echo "  source after: $(count 0 100 0 minecraft:stone), target after: $(count 5 100 0 minecraft:stone)"
[ "$(count 0 100 0 minecraft:stone)" = 0 ] || fail "the source chest is not empty"
[ "$(count 5 100 0 minecraft:stone)" = 20 ] || fail "the target chest did not receive all 20 stone"

echo "== A2: /xnet speed 40 slows the same extractor to one item per 40 ticks =="
refill 0 100 0 20
say "xnet speed 1 100 1 0 1 100 0 west 40"
ctl wait 3 >/dev/null
expect_info 1 100 1 "1,100,0 west extract, 1 item every 40 ticks"
before=$(count 5 100 0 minecraft:stone)
ctl wait 200 >/dev/null
after=$(count 5 100 0 minecraft:stone)
moved=$(( after - before ))
echo "  200 ticks at 40 ticks an operation moved $moved (expected about 5)"
[ "$moved" -ge 3 ] || fail "only $moved items in 200 ticks at 40 ticks an operation"
[ "$moved" -le 7 ] || fail "$moved items in 200 ticks at 40 ticks an operation"
say "xnet speed 1 100 1 0 1 100 0 west 10"
ctl wait 3 >/dev/null
expect_info 1 100 1 "1,100,0 west extract, 1 item every 10 ticks"

echo "== A3: a filter decides what the extractor takes =="
refill 0 100 0 4
say "xnet filter 1 100 1 0 1 100 0 west minecraft:dirt"
ctl wait 3 >/dev/null
expect_info 1 100 1 "filter minecraft:dirt"
say "xnet filter 1 100 1 0 1 100 0 west minecraft:cobblestone"
ctl wait 2 >/dev/null
expect_info 1 100 1 "filter minecraft:dirt minecraft:cobblestone"
say "xnet unfilter 1 100 1 0 1 100 0 west minecraft:cobblestone"
ctl wait 3 >/dev/null
expect_info 1 100 1 "1,100,0 west extract, 1 item every 10 ticks, priority 0, filter minecraft:dirt"
before=$(count 5 100 0 minecraft:stone)
ctl wait 100 >/dev/null
after=$(count 5 100 0 minecraft:stone)
echo "  whitelist dirt over 100 ticks moved $(( after - before ))"
[ "$(( after - before ))" = 0 ] || fail "a whitelist for dirt still took stone"
say "xnet filter 1 100 1 0 1 100 0 west -"
ctl wait 3 >/dev/null
expect_info 1 100 1 "1,100,0 west extract, 1 item every 10 ticks, priority 0, filter all"
for _ in $(seq 1 60); do
    [ "$(count 0 100 0 minecraft:stone)" = 0 ] && break
    ctl wait 20 >/dev/null
done
[ "$(count 0 100 0 minecraft:stone)" = 0 ] || fail "clearing the filter did not let the stone move"
echo "  filter cleared: source 0, target $(count 5 100 0 minecraft:stone)"

say "xnet filter 1 100 1 0 1 100 0 west minecraft:stone"
ctl wait 2 >/dev/null
say "xnet blacklist 1 100 1 0 1 100 0 west on"
ctl wait 3 >/dev/null
expect_info 1 100 1 "filter not minecraft:stone"
before=$(count 5 100 0 minecraft:stone)
refill 0 100 0 4
ctl wait 100 >/dev/null
after=$(count 5 100 0 minecraft:stone)
echo "  blacklist stone over 100 ticks moved $(( after - before )), source $(count 0 100 0 minecraft:stone)"
[ "$(( after - before ))" = 0 ] || fail "a blacklist for stone still took stone"
[ "$(count 0 100 0 minecraft:stone)" = 4 ] || fail "a blacklist for stone emptied the source"
say "xnet blacklist 1 100 1 0 1 100 0 west off"
ctl wait 2 >/dev/null
say "xnet filter 1 100 1 0 1 100 0 west -"
ctl wait 3 >/dev/null
expect_info 1 100 1 "1,100,0 west extract, 1 item every 10 ticks, priority 0, filter all"

echo "== B: a cable with no controller moves nothing (control) =="
ctl wait 100 >/dev/null
echo "  source: $(count 7 100 0 minecraft:stone), target: $(count 11 100 0 minecraft:stone)"
[ "$(count 7 100 0 minecraft:stone)" = 4 ] || fail "the controllerless source lost stone"
[ "$(count 11 100 0 minecraft:stone)" = 0 ] || fail "stone moved without a controller"

echo "== B2: a controller that touches only a cable has no network (control) =="
charge_xnet 15 100 1 100000
say "xnet channel 15 100 1 0 item"
ctl wait 2 >/dev/null
say "xnet connector 15 100 1 0 14 100 0 west ext"
ctl wait 2 >/dev/null
say "xnet connector 15 100 1 0 17 100 0 east ins"
ctl wait 3 >/dev/null
expect_info 15 100 1 "network none"
ctl wait 100 >/dev/null
echo "  source: $(count 13 100 0 minecraft:stone), target: $(count 18 100 0 minecraft:stone)"
[ "$(count 13 100 0 minecraft:stone)" = 4 ] || fail "the source lost stone to a controller with no network"
[ "$(count 18 100 0 minecraft:stone)" = 0 ] || fail "stone moved through a controller that touches only a cable"

echo "== C: a full destination refuses the items (control) =="
charge_xnet 24 100 1 100000
say "xnet channel 24 100 1 0 item"
ctl wait 2 >/dev/null
say "xnet connector 24 100 1 0 24 100 0 west ext"
ctl wait 2 >/dev/null
say "xnet connector 24 100 1 0 27 100 0 east ins"
ctl wait 3 >/dev/null
expect_info 24 100 1 "27,100,0 east insert"
ctl wait 100 >/dev/null
echo "  source: $(count 23 100 0 minecraft:stone), target stone: $(count 28 100 0 minecraft:stone), target dirt: $(count 28 100 0 minecraft:dirt)"
[ "$(count 23 100 0 minecraft:stone)" = 4 ] || fail "the source lost stone into a full target"
[ "$(count 28 100 0 minecraft:stone)" = 0 ] || fail "the full target took stone"
[ "$(count 28 100 0 minecraft:dirt)" = 1728 ] || fail "the full target lost its dirt"

echo "== C2: the higher-priority inserter takes the items =="
# A second destination on the same run: the connector at (32,100,1) hangs off the
# cable at (32,100,0) and serves the chest at (32,100,2) through its south side.
block_at 29 0 minecraft:chest
block_at 30 0 xnet:connector
block_at 31 0 xnet:netcable
block_at 32 0 xnet:netcable
block_at 33 0 xnet:connector
block_at 34 0 minecraft:chest
block_at 32 1 xnet:connector
block_at 32 2 minecraft:chest
block_at 30 1 xnet:controller
ctl wait 8
charge_xnet 30 100 1 100000
say "xnet channel 30 100 1 0 item"
ctl wait 2 >/dev/null
say "xnet connector 30 100 1 0 30 100 0 west ext"
ctl wait 2 >/dev/null
say "xnet connector 30 100 1 0 33 100 0 east ins"
ctl wait 2 >/dev/null
say "xnet connector 30 100 1 0 32 100 1 south ins"
ctl wait 2 >/dev/null
say "xnet priority 30 100 1 0 32 100 1 south 5"
ctl wait 3 >/dev/null
expect_info 30 100 1 "32,100,1 south insert, 1 item every 10 ticks, priority 5"
expect_info 30 100 1 "33,100,0 east insert, 1 item every 10 ticks, priority 0"
refill 29 100 0 4
for _ in $(seq 1 60); do
    [ "$(count 32 100 2 minecraft:stone)" = 4 ] && break
    ctl wait 20 >/dev/null
done
echo "  priority 5 wins: south $(count 32 100 2 minecraft:stone), east $(count 34 100 0 minecraft:stone)"
[ "$(count 32 100 2 minecraft:stone)" = 4 ] || fail "the priority-5 inserter did not take the items"
[ "$(count 34 100 0 minecraft:stone)" = 0 ] || fail "the priority-0 inserter took items a higher priority wanted"
say "xnet priority 30 100 1 0 33 100 0 east 9"
ctl wait 3 >/dev/null
expect_info 30 100 1 "33,100,0 east insert, 1 item every 10 ticks, priority 9"
refill 29 100 0 4
for _ in $(seq 1 60); do
    [ "$(count 34 100 0 minecraft:stone)" = 4 ] && break
    ctl wait 20 >/dev/null
done
echo "  priority 9 wins: south $(count 32 100 2 minecraft:stone), east $(count 34 100 0 minecraft:stone)"
[ "$(count 34 100 0 minecraft:stone)" = 4 ] || fail "the higher-priority inserter did not win after the change"
[ "$(count 32 100 2 minecraft:stone)" = 4 ] || fail "the lower-priority inserter took items the higher one wanted"

echo "== F: how much one operation carries, and where it goes =="
# chest(36) - connector(37) - cable(38) - cable(39) - connector(40) - chest(41),
# controller at (37,100,1). A second inserter, (38,100,1) on the cable at (38,0),
# serves the chest above it at (38,100,2) through its south side.
block_at 36 0 minecraft:chest
block_at 37 0 xnet:connector
block_at 38 0 xnet:netcable
block_at 39 0 xnet:netcable
block_at 40 0 xnet:connector
block_at 41 0 minecraft:chest
block_at 38 1 xnet:connector
block_at 38 2 minecraft:chest
block_at 37 1 xnet:controller
ctl wait 8
charge_xnet 37 100 1 100000
say "xnet channel 37 100 1 0 item"
ctl wait 2
say "xnet connector 37 100 1 0 37 100 0 west ext"
ctl wait 2
say "xnet connector 37 100 1 0 40 100 0 east ins"
ctl wait 3

echo "== F1: stack mode moves the whole slot in one operation =="
say "xnet speed 37 100 1 0 37 100 0 west 200"
ctl wait 3
if [ "$SELFTEST" = amount ]; then
    echo "  SELFTEST: the stack mode is left at its default (single)"
else
    say "xnet stack 37 100 1 0 37 100 0 west stack"
    ctl wait 3
    expect_info 37 100 1 "37,100,0 west extract, 64 items every 200 ticks, priority 0, filter all, stack"
fi
# The baseline is read before the refill: the destination is fed only by this
# channel, so nothing can arrive while the source is empty, and an operation
# that drains the refilled slot before the post-refill read can no longer make
# the delta read 0 (the F1 race seen as "moved 0 of 20, source 0").
before=$(count 41 100 0 minecraft:stone)
refill 36 100 0 20
# One operation is due per 200 ticks; poll for it (a single missed drain at
# the due tick on a slow hosted runner must not read as 0 moved - the known
# F1 flake, runs 49607487077 and the screens slice). The source holds
# exactly the 20, so polling longer cannot overshoot the assertion.
for _ in $(seq 1 60); do
    [ "$(count 41 100 0 minecraft:stone)" = "$(( before + 20 ))" ] && break
    ctl wait 20 >/dev/null
done
after=$(count 41 100 0 minecraft:stone)
moved=$(( after - before ))
echo "  one operation at 200 ticks moved $moved of 20 (single would move 1; source $(count 36 100 0 minecraft:stone))"
[ "$moved" = 20 ] || fail "one operation moved $moved of 20 items, not the whole slot (source $(count 36 100 0 minecraft:stone))"
[ "$(count 36 100 0 minecraft:stone)" = 0 ] || fail "the stack mode left items in the source"
say "xnet speed 37 100 1 0 37 100 0 west 10"
say "xnet stack 37 100 1 0 37 100 0 west single"
ctl wait 3

echo "== F2: count mode takes the configured amount per operation =="
fresh_chest 36 0
fresh_chest 41 0
say "xnet stack 37 100 1 0 37 100 0 west count"
ctl wait 2
say "xnet amount 37 100 1 0 37 100 0 west 16"
ctl wait 3
expect_info 37 100 1 "37,100,0 west extract, 16 items every 10 ticks, priority 0, filter all, count"
refill 36 100 0 512
ctl wait 100
moved=$(count 41 100 0 minecraft:stone)
echo "  100 ticks at 16 an operation moved $moved (single would be about 10)"
[ "$moved" -ge 120 ] || fail "count mode moved only $moved items in 100 ticks"
[ "$moved" -le 200 ] || fail "count mode moved $moved items in 100 ticks, more than 16 an operation allows"

echo "== F3: a stock count caps the destination =="
fresh_chest 36 0
fresh_chest 41 0
say "xnet stack 37 100 1 0 37 100 0 west single"
ctl wait 2
say "xnet count 37 100 1 0 40 100 0 east 5"
ctl wait 3
expect_info 37 100 1 "40,100,0 east insert, 1 item every 10 ticks, priority 0, filter all, single, stock 5"
refill 36 100 0 20
ctl wait 200
echo "  stock 5 over 200 ticks: target $(count 41 100 0 minecraft:stone), source $(count 36 100 0 minecraft:stone)"
[ "$(count 41 100 0 minecraft:stone)" = 5 ] || fail "the destination did not stop at its stock of 5"
[ "$(count 36 100 0 minecraft:stone)" = 15 ] || fail "the source lost items the destination refused"

echo "== F4: a count on the extractor keeps items in the source =="
fresh_chest 36 0
fresh_chest 41 0
say "xnet count 37 100 1 0 40 100 0 east -"
ctl wait 2
say "xnet count 37 100 1 0 37 100 0 west 5"
ctl wait 3
expect_info 37 100 1 "37,100,0 west extract, 1 item every 10 ticks, priority 0, filter all, single, keep 5"
refill 36 100 0 20
ctl wait 200
echo "  keep 5 over 200 ticks: source $(count 36 100 0 minecraft:stone), target $(count 41 100 0 minecraft:stone)"
[ "$(count 36 100 0 minecraft:stone)" = 5 ] || fail "the extractor did not keep its 5 items"
[ "$(count 41 100 0 minecraft:stone)" = 15 ] || fail "the extractor did not move the other 15"
say "xnet count 37 100 1 0 37 100 0 west -"
ctl wait 3

echo "== F5: round robin uses both inserters; priority fills one =="
say "xnet connector 37 100 1 0 38 100 1 south ins"
ctl wait 2
say "xnet mode 37 100 1 0 roundrobin"
ctl wait 3
expect_info 37 100 1 "channel 0 item, 3 connector(s), roundrobin"
fresh_chest 36 0
fresh_chest 41 0
fresh_chest 38 2
refill 36 100 0 20
ctl wait 200
east=$(count 41 100 0 minecraft:stone)
south=$(count 38 100 2 minecraft:stone)
echo "  round robin: east $east, south $south"
[ "$east" -ge 5 ] || fail "round robin never used the east inserter ($east)"
[ "$south" -ge 5 ] || fail "round robin never used the south inserter ($south)"
[ $(( east + south )) -ge 18 ] || fail "round robin lost items (east $east, south $south)"
say "xnet mode 37 100 1 0 priority"
ctl wait 3
expect_info 37 100 1 "channel 0 item, 3 connector(s), priority"
fresh_chest 36 0
fresh_chest 41 0
fresh_chest 38 2
refill 36 100 0 20
ctl wait 200
east=$(count 41 100 0 minecraft:stone)
south=$(count 38 100 2 minecraft:stone)
echo "  priority: east $east, south $south"
[ $(( east + south )) -ge 18 ] || fail "priority lost items (east $east, south $south)"
[ "$east" = 0 ] || [ "$south" = 0 ] || fail "priority used both inserters (east $east, south $south)"

echo "== F6: an unknown stack mode is refused and changes nothing =="
say "xnet stack 37 100 1 0 37 100 0 west sideways"
ctl wait 3
expect_chat "the stack mode is single, stack or count"
expect_info 37 100 1 "37,100,0 west extract, 1 item every 10 ticks, priority 0, filter all, single"

# Leave a non-default set behind for D: count 16, round robin.
say "xnet stack 37 100 1 0 37 100 0 west count"
ctl wait 2
say "xnet amount 37 100 1 0 37 100 0 west 16"
ctl wait 2
say "xnet mode 37 100 1 0 roundrobin"
ctl wait 3

echo "== G: the controller's FE buffer, the jar's cost, drain-to-0 and recharge =="
# chest(43) - connector(44) - cable(45) - connector(46) - chest(47) on z=6,
# controller at (44,100,7) touching connector (44,100,6). The run is RED, not
# blue: the controller is also adjacent to the blue H run at (44,100,8), and
# two controllers sharing one blob are both in the ERROR state (0.2.35), so
# the G network keeps a colour of its own (the colour is not what G proves).
block_at 43 6 minecraft:chest
block_at 44 6 xnet:connector_red
block_at 45 6 xnet:netcable_red
block_at 46 6 xnet:connector_red
block_at 47 6 minecraft:chest
block_at 44 7 xnet:controller
ctl wait 8
refill 43 100 6 64
# A known buffer while no channel is enabled: no tick cost can move it.
charge_xnet 44 100 7 600
expect_info 44 100 7 "energy 600/100000 FE"
# No extractor exists yet, so the destination is still empty here; after
# enabling, an operation can fire within the setup ticks themselves.
[ "$(count 47 100 6 minecraft:stone)" = 0 ] || fail "the destination held stone before the channel ever ran"
say "xnet channel 44 100 7 0 item"
ctl wait 2
say "xnet connector 44 100 7 0 44 100 6 west ext"
ctl wait 2
say "xnet connector 44 100 7 0 46 100 6 east ins"
ctl wait 3
read -r held0 ops0 tick0 <<< "$(snap_energy 44 100 7)"
ctl wait 200
read -r held1 ops1 tick1 <<< "$(snap_energy 44 100 7)"
dest1=$(count 47 100 6 minecraft:stone)
delta=$(( held0 - held1 ))
ticks=$(( tick1 - tick0 ))
ops=$(( ops1 - ops0 ))
expected=$(( ticks + ops * 2 ))
echo "  buffer $held0 -> $held1 FE over $ticks ticks with $ops paid operation(s): drop $delta FE, jar formula $ticks*1 + $ops*2 = $expected; destination holds $dest1 stone"
if [ "$SELFTEST" = energy ]; then
    fail "SELFTEST: the observed buffer drop was $delta FE over $ticks ticks and $ops operations (the jar formula demands $expected), so the check is alive"
fi
[ "$delta" = "$expected" ] || fail "the buffer drop $delta FE is not the jar formula over $ticks ticks and $ops operations ($expected)"
[ "$ops" -ge 10 ] || fail "only $ops operations were paid in $ticks ticks at one per 10 ticks"
# The destination is read just after the second snapshot. It differs from
# the paid total (ops1, every attempt since enable) by at most one either
# way: an operation that fires between registering the extractor and the
# inserter pays 2 FE but moves nothing (no destination yet), and one more
# may fire between the snapshot and the count read. The source is fed
# throughout, so no other paid operation can fail to move its one item.
[ "$dest1" -ge $(( ops1 - 1 )) ] && [ "$dest1" -le $(( ops1 + 1 )) ] \
    || fail "the destination holds $dest1 stone but $ops1 operations were paid in total (single mode moves one per operation)"

echo "== G2: drained to zero the channel stops and the source keeps its stone =="
drained=0
for _ in $(seq 1 80); do
    read -r held1 ops1 tick1 <<< "$(snap_energy 44 100 7)"
    if [ "$held1" = 0 ]; then drained=1; break; fi
    ctl wait 10 >/dev/null
done
[ "$drained" = 1 ] || fail "the buffer never drained to 0 (still $held1 FE)"
ops_drained=$ops1
src_drained=$(count 43 100 6 minecraft:stone)
dest_drained=$(count 47 100 6 minecraft:stone)
echo "  drained: buffer 0, $ops_drained paid operation(s), source $src_drained, destination $dest_drained"
ctl wait 50
read -r held1 ops1 tick1 <<< "$(snap_energy 44 100 7)"
echo "  50 ticks unpowered: buffer $held1, $ops1 operation(s), source $(count 43 100 6 minecraft:stone), destination $(count 47 100 6 minecraft:stone)"
[ "$held1" = 0 ] || fail "an unpowered controller's buffer moved to $held1 FE"
[ "$ops1" = "$ops_drained" ] || fail "operations were paid with an empty buffer ($ops_drained -> $ops1)"
[ "$(count 43 100 6 minecraft:stone)" = "$src_drained" ] || fail "the source lost stone with an empty buffer"
[ "$(count 47 100 6 minecraft:stone)" = "$dest_drained" ] || fail "items moved with an empty buffer"

echo "== G3: a recharge through the energy capability resumes movement =="
charge_xnet 44 100 7 500
ctl wait 50
dest2=$(count 47 100 6 minecraft:stone)
read -r held1 ops1 tick1 <<< "$(snap_energy 44 100 7)"
echo "  recharged 500 FE: destination $dest_drained -> $dest2, buffer $held1 FE, $ops1 operation(s)"
[ "$dest2" -gt "$dest_drained" ] || fail "movement did not resume after the recharge"
[ "$ops1" -gt "$ops_drained" ] || fail "no operation was paid after the recharge"
[ "$held1" -gt 0 ] || fail "the recharged buffer is already empty"
[ "$held1" -lt 500 ] || fail "the recharged buffer did not pay for the resumed movement ($held1 FE)"

echo "== H0: an extractor on a charged xnet controller moves nothing (receive-only) =="
# controllerB(49,8) - connector(50,8) - cable(51,8) - connector(52,8) -
# flux storage(53,8); controllerA(50,9) touches connector (50,8). A's
# energy channel extracts west from B and inserts east into the storage.
block_at 49 8 xnet:controller
block_at 50 8 xnet:connector
block_at 51 8 xnet:netcable
block_at 52 8 xnet:connector
block_at 53 8 fluxnetworks:basic_flux_storage
block_at 50 9 xnet:controller
# A red connector under controllerB, so it inherits red from the lowest
# touched connector instead of blue: A and B both touch connector (50,8), and
# two controllers sharing one blob are both in the ERROR state (0.2.35), which
# would freeze the very channel this control drains. B is still the block
# behind the connector that A extracts from; only its network colour moves.
block_at 49 7 xnet:connector_red
ctl wait 8
state=$(ctl block 53 100 8 | jq -r '.state // .name // "unknown"')
echo "  sink block at 53,100,8: $state"
# Sibling-pin gate (0.2.7 recut at 7ec3f5b): the energy pair leg runs only
# when the fluxnetworks sibling registers in this game; its package pins
# 11cd443 while the game is at 7ec3f5b, so the leg is stated
# blocked(parent-pin) instead of failing the run (single-package legs and
# the logic pair leg still prove the recut bytes).
FLUX_OK=0
case "$state" in fluxnetworks:basic_flux_storage*) FLUX_OK=1 ;; esac
if [ "$FLUX_OK" = 1 ]; then
say "fluxnetworks network 20 53 100 8"
ctl wait 2 >/dev/null
say "fluxnetworks energy 0 53 100 8"
ctl wait 2 >/dev/null
charge_xnet 49 100 8 100000
charge_xnet 50 100 9 100000
say "xnet channel 50 100 9 0 energy"
ctl wait 2 >/dev/null
say "xnet connector 50 100 9 0 50 100 8 west ext"
ctl wait 2 >/dev/null
say "xnet connector 50 100 9 0 52 100 8 east ins"
ctl wait 3 >/dev/null
expect_info 50 100 9 "channel 0 energy, 2 connector(s)"
expect_info 50 100 9 "50,100,8 west extract, 10000 FE/tick, priority 0"
ctl wait 30 >/dev/null
read -r sink_amt sink_tick <<< "$(snap_flux 53 100 8)"
read -r b_held b_ops b_tick <<< "$(snap_energy 49 100 8)"
echo "  extractor on the charged controller: sink $sink_amt FE, source controller $b_held FE"
[ "$sink_amt" = 0 ] || fail "the energy channel extracted $sink_amt FE from a receive-only controller"
[ "$b_held" = 100000 ] || fail "the receive-only controller's buffer moved to $b_held FE"

echo "== H: the energy channel moves exact FE, minus the exact G costs =="
# flux storage(43,8) - connector(44,8) - cable(45,8) - cable(46,8) -
# connector(47,8) - flux storage(48,8); controller(44,9) on connector (44,8).
block_at 43 8 fluxnetworks:basic_flux_storage
block_at 44 8 xnet:connector
block_at 45 8 xnet:netcable
block_at 46 8 xnet:netcable
block_at 47 8 xnet:connector
block_at 48 8 fluxnetworks:basic_flux_storage
block_at 44 9 xnet:controller
ctl wait 8
for pos in "44 8" "47 8"; do
    set -- $pos
    state=$(ctl block "$1" 100 "$2" | jq -r '.state // .name // "unknown"')
    case "$state" in xnet:connector*) ;; *) fail "the connector at $1,100,$2 did not register: $state" ;; esac
done
state=$(ctl block 43 100 8 | jq -r '.state // .name // "unknown"')
case "$state" in fluxnetworks:basic_flux_storage*) ;; *) fail "the source storage did not register: $state" ;; esac
say "fluxnetworks network 10 43 100 8"
ctl wait 2 >/dev/null
say "fluxnetworks network 20 48 100 8"
ctl wait 2 >/dev/null
say "fluxnetworks energy 100000 43 100 8"
ctl wait 3 >/dev/null
say "fluxnetworks energy 0 48 100 8"
ctl wait 2 >/dev/null
read -r src0 src_t0 <<< "$(snap_flux 43 100 8)"
read -r sink0 sink_t0 <<< "$(snap_flux 48 100 8)"
echo "  source known FE: $src0 (parsed), sink $sink0"
[ "$src0" = 100000 ] || fail "the source did not hold the known 100000 FE ($src0)"
[ "$sink0" = 0 ] || fail "the sink was not empty ($sink0 FE)"
charge_xnet 44 100 9 600
say "xnet channel 44 100 9 0 energy"
ctl wait 2 >/dev/null
say "xnet connector 44 100 9 0 44 100 8 west ext"
ctl wait 2 >/dev/null
# Set the extractor's 100 FE/tick rate before the inserter exists, so no
# setup tick moves at the fresh-connector default rate (10,000 FE/tick).
say "xnet rate 44 100 9 0 44 100 8 west 100"
ctl wait 2 >/dev/null
say "xnet connector 44 100 9 0 47 100 8 east ins"
ctl wait 2 >/dev/null
say "xnet rate 44 100 9 0 47 100 8 east 100"
ctl wait 3 >/dev/null
expect_info 44 100 9 "channel 0 energy, 2 connector(s)"
expect_info 44 100 9 "44,100,8 west extract, 100 FE/tick, priority 0"
expect_info 44 100 9 "47,100,8 east insert, 100 FE/tick, priority 0"
expect_info 44 100 8 "channel 0 44,100,8 west extract, 100 FE/tick"
# Burn the 600 FE budget to a frozen 0 (200 paid ticks), then snapshot the
# frozen state: source, sink and the paid-operation counter all static.
drain_frozen 44 100 9
read -r c_held0 c_ops0 c_tick0 <<< "$(snap_energy 44 100 9)"
read -r s_amt0 s_t0 <<< "$(snap_flux 43 100 8)"
read -r k_amt0 k_t0 <<< "$(snap_flux 48 100 8)"
[ "$c_held0" = 0 ] || fail "the frozen snapshot was not at 0 FE ($c_held0)"
echo "  frozen: source $s_amt0 FE, sink $k_amt0 FE, $c_ops0 paid operation(s), buffer 0"
# A 150 FE window at 1 (channel) + 2 (operation) per tick is exactly 50
# paid energy ticks; at 100 FE/tick both ends it moves exactly 5000 FE.
charge_xnet 44 100 9 150
drain_frozen 44 100 9
read -r c_held1 c_ops1 c_tick1 <<< "$(snap_energy 44 100 9)"
read -r s_amt1 s_t1 <<< "$(snap_flux 43 100 8)"
read -r k_amt1 k_t1 <<< "$(snap_flux 48 100 8)"
ops_delta=$(( c_ops1 - c_ops0 ))
moved_src=$(( s_amt0 - s_amt1 ))
moved_sink=$(( k_amt1 - k_amt0 ))
expected_moved=$(( 100 * ops_delta ))
echo "  window: $ops_delta paid energy tick(s) at 100 FE/tick: source lost $moved_src FE, sink gained $moved_sink FE, expected $expected_moved; buffer 0 + 150 charge - (1+2)*$ops_delta = $(( 150 - 3 * ops_delta )) (held $c_held1)"
if [ "$SELFTEST" = energychannel ]; then
    fail "SELFTEST: the energy channel moved $moved_sink FE into the sink (source lost $moved_src FE) in $ops_delta paid ticks at 100 FE/tick, so the check is alive"
fi
[ "$ops_delta" = 50 ] || fail "the 150 FE window paid $ops_delta energy ticks, expected exactly 50"
[ "$moved_src" = "$expected_moved" ] || fail "the source lost $moved_src FE in $ops_delta paid ticks at 100 FE/tick, expected $expected_moved"
[ "$moved_sink" = "$expected_moved" ] || fail "the sink gained $moved_sink FE in $ops_delta paid ticks at 100 FE/tick, expected $expected_moved"
[ "$moved_src" = "$moved_sink" ] || fail "transport was not conserved: source lost $moved_src FE, sink gained $moved_sink FE"
[ "$c_held1" = 0 ] || fail "the controller buffer did not end the window at 0 FE ($c_held1)"

echo "== H2: a drained source stops the sink; a capability recharge resumes =="
# Frozen at buffer 0: set the source to exactly 250 FE and let a 300 FE
# window (100 paid ticks) drain it: 100 + 100 + 50, then the sink stops.
say "fluxnetworks energy 250 43 100 8"
ctl wait 3 >/dev/null
read -r s_amt0 s_t0 <<< "$(snap_flux 43 100 8)"
read -r k_amt0 k_t0 <<< "$(snap_flux 48 100 8)"
[ "$s_amt0" = 250 ] || fail "the source was not set to the known 250 FE ($s_amt0)"
charge_xnet 44 100 9 300
drain_frozen 44 100 9
read -r s_amt1 s_t1 <<< "$(snap_flux 43 100 8)"
read -r k_amt1 k_t1 <<< "$(snap_flux 48 100 8)"
echo "  drained window: source $s_amt0 -> $s_amt1 FE, sink gained $(( k_amt1 - k_amt0 )) FE"
[ "$s_amt1" = 0 ] || fail "the source did not drain to 0 FE ($s_amt1)"
[ $(( k_amt1 - k_amt0 )) = 250 ] || fail "the sink gained $(( k_amt1 - k_amt0 )) FE from a 250 FE source, expected exactly 250"
ctl wait 20 >/dev/null
read -r k_amt2 k_t2 <<< "$(snap_flux 48 100 8)"
[ "$k_amt2" = "$k_amt1" ] || fail "the sink kept gaining at a drained source ($k_amt1 -> $k_amt2 FE)"
echo "  sink stopped at $k_amt2 FE with the source drained"
# Recharge the source through its ENERGY capability (the harness charge
# surface a generator would use) and watch movement resume exactly.
say "xnet charge 43 100 8 250"
ctl wait 3 >/dev/null
expect_chat "charged 43,100,8 with 250 FE (250 FE stored)"
read -r s_amt0 s_t0 <<< "$(snap_flux 43 100 8)"
read -r k_amt0 k_t0 <<< "$(snap_flux 48 100 8)"
[ "$s_amt0" = 250 ] || fail "the capability recharge did not store 250 FE in the source ($s_amt0)"
charge_xnet 44 100 9 150
drain_frozen 44 100 9
read -r s_amt1 s_t1 <<< "$(snap_flux 43 100 8)"
read -r k_amt1 k_t1 <<< "$(snap_flux 48 100 8)"
echo "  recharged window: source $s_amt0 -> $s_amt1 FE, sink gained $(( k_amt1 - k_amt0 )) FE"
[ "$s_amt1" = 0 ] || fail "the recharged source did not drain again ($s_amt1 FE left)"
[ $(( k_amt1 - k_amt0 )) = 250 ] || fail "movement did not resume exactly after the recharge (sink gained $(( k_amt1 - k_amt0 )) FE)"

echo "== AK: the energy connector's minmax stock level =="
# The H lane again: flux(43,8) - connector(44,8) - cable(45,8)/(46,8) -
# connector(47,8) - flux(48,8); controller(44,9) on connector (44,8).
# Upstream's energy minmax is a disable gate, not a clamp
# (`EnergyConnectorSettings.java:42,158-160`; `EnergyChannelSettings.java:
# 117-123,184-190`; its own tooltip is "Disable ... if energy is too
# low/high"): an extractor is skipped while its connected block is under
# the count and an inserter once the destination is at it. The inserter's
# rate is 100 FE/tick (H), so a stock level of 500 is met exactly.
say "fluxnetworks energy 100000 43 100 8"
ctl wait 3 >/dev/null
say "fluxnetworks energy 0 48 100 8"
ctl wait 3 >/dev/null
say "xnet minmax 44 100 9 0 47 100 8 east 500"
ctl wait 2 >/dev/null
expect_info 44 100 9 "47,100,8 east insert, 100 FE/tick, priority 0, minmax 500"
charge_xnet 44 100 9 300
drain_frozen 44 100 9
read -r ak_s1 ak_st1 <<< "$(snap_flux 43 100 8)"
read -r ak_k1 ak_kt1 <<< "$(snap_flux 48 100 8)"
echo "  sink minmax window: sink $ak_k1 FE (minmax 500), source $ak_s1 FE"
if [ "$SELFTEST" = energyminmax ]; then
    fail "SELFTEST: minmax 500 stocked the sink to $ak_k1 FE (source $ak_s1 FE), so the check is alive"
fi
[ "$ak_k1" = 500 ] || fail "minmax 500 stocked the sink to $ak_k1 FE, expected exactly 500"
[ "$ak_s1" = 99500 ] || fail "the source lost $(( 100000 - ak_s1 )) FE for a 500 FE stock, expected exactly 500"
# The gate holds: the same paid window moves nothing more.
charge_xnet 44 100 9 300
drain_frozen 44 100 9
read -r ak_k2 ak_kt2 <<< "$(snap_flux 48 100 8)"
echo "  sink minmax second window: sink $ak_k1 -> $ak_k2 FE"
[ "$ak_k2" = 500 ] || fail "the second window moved the sink past its stock level ($ak_k1 -> $ak_k2)"
# Differential: without the stock level the same window moves FE again.
say "xnet minmax 44 100 9 0 47 100 8 east -"
ctl wait 2 >/dev/null
charge_xnet 44 100 9 300
drain_frozen 44 100 9
read -r ak_k3 ak_kt3 <<< "$(snap_flux 48 100 8)"
echo "  without minmax: sink $ak_k2 -> $ak_k3 FE"
[ "$ak_k3" -gt 500 ] || fail "clearing the stock level did not resume the transfer ($ak_k3)"
# Extractor side (MIN): a source under the count is disabled; at or over
# it the extractor runs - the gate is a threshold, not a clamp.
say "fluxnetworks energy 400 43 100 8"
ctl wait 3 >/dev/null
say "xnet minmax 44 100 9 0 44 100 8 west 500"
ctl wait 2 >/dev/null
expect_info 44 100 9 "44,100,8 west extract, 100 FE/tick, priority 0, minmax 500"
read -r ak_k4 ak_kt4 <<< "$(snap_flux 48 100 8)"
charge_xnet 44 100 9 300
drain_frozen 44 100 9
read -r ak_s5 ak_st5 <<< "$(snap_flux 43 100 8)"
read -r ak_k5 ak_kt5 <<< "$(snap_flux 48 100 8)"
echo "  extractor minmax under the level: source $ak_s5 FE, sink +$(( ak_k5 - ak_k4 ))"
[ "$ak_s5" = 400 ] || fail "the extractor moved FE from a source below its min ($ak_s5)"
[ "$ak_k5" = "$ak_k4" ] || fail "the sink gained $(( ak_k5 - ak_k4 )) FE from a source below its min"
say "fluxnetworks energy 600 43 100 8"
ctl wait 3 >/dev/null
charge_xnet 44 100 9 300
drain_frozen 44 100 9
read -r ak_s6 ak_st6 <<< "$(snap_flux 43 100 8)"
echo "  extractor minmax at 600: source 600 -> $ak_s6 FE"
[ "$ak_s6" = 400 ] || fail "the extractor stopped at $ak_s6 FE, expected 400 (100 FE operations while the level was at or over 500)"
say "xnet minmax 44 100 9 0 44 100 8 west -"
ctl wait 2 >/dev/null
# The jar's energy connector has no filter at all (its GUI offers mode,
# priority, rate and minmax only, `EnergyConnectorSettings.java:114-127`):
# the command says so instead of editing another kind's entry.
say "xnet filter 44 100 9 0 44 100 8 west minecraft:stone"
ctl wait 2 >/dev/null
expect_chat "an energy connector has no filter"
else
echo "  BLOCKED(parent-pin): energy legs H0/H/H2 skipped — the fluxnetworks storage did not register in this game (sibling package pins 11cd443, game at 7ec3f5b)"
fi

echo "== Q: the fluid channel moves exact mB, minus the exact G costs =="
# rancher(56,8) - connector(57,8) - cable(58,8) - cable(59,8) -
# connector(60,8) - rancher(61,8); controller(57,9) on connector (57,8).
block_at 56 8 industrialforegoing:animal_rancher
block_at 57 8 xnet:connector
block_at 58 8 xnet:netcable
block_at 59 8 xnet:netcable
block_at 60 8 xnet:connector
block_at 61 8 industrialforegoing:animal_rancher
block_at 57 9 xnet:controller
ctl wait 8
for pos in "57 8" "60 8"; do
    set -- $pos
    state=$(ctl block "$1" 100 "$2" | jq -r '.state // .name // "unknown"')
    case "$state" in xnet:connector*) ;; *) fail "the connector at $1,100,$2 did not register: $state" ;; esac
done
state=$(ctl block 56 100 8 | jq -r '.state // .name // "unknown"')
echo "  source block at 56,100,8: $state"
# Sibling-pin gate, as for H above: the fluid pair leg runs only when the
# industrialforegoing sibling registers in this game.
IF_OK=0
case "$state" in industrialforegoing:animal_rancher*) IF_OK=1 ;; esac
if [ "$IF_OK" = 1 ]; then
state=$(ctl block 61 100 8 | jq -r '.state // .name // "unknown"')
case "$state" in industrialforegoing:animal_rancher*) ;; *) fail "the sink rancher did not register: $state" ;; esac
# Seed the source tank to a known 8,000 mB through its own setter, read
# back parsed (capability amount and fluid) before any channel exists.
say "industrialforegoing milk 56 100 8 8000"
ctl wait 3 >/dev/null
read -r src0 srcf0 src_t0 <<< "$(snap_rancher 56 100 8)"
read -r sink0 sinkf0 sink_t0 <<< "$(snap_rancher 61 100 8)"
echo "  source known mB: $src0 (parsed, $srcf0), sink $sink0"
[ "$src0" = 8000 ] || fail "the source did not hold the known 8000 mB ($src0)"
[ "$srcf0" = "industrialforegoing:milk" ] || fail "the source fluid was not milk ($srcf0)"
[ "$sink0" = 0 ] || fail "the sink was not empty ($sink0 mB)"
# Both entries are added while the controller buffer is 0, so no tick cost
# or operation cost can be paid (and nothing can move) before the window.
say "xnet channel 57 100 9 0 fluid"
ctl wait 2 >/dev/null
say "xnet connector 57 100 9 0 60 100 8 east ins"
ctl wait 2 >/dev/null
say "xnet connector 57 100 9 0 57 100 8 west ext"
ctl wait 3 >/dev/null
expect_info 57 100 9 "channel 0 fluid, 2 connector(s)"
expect_info 57 100 9 "57,100,8 west extract, 1000 mB per operation every 20 ticks, priority 0"
expect_info 57 100 9 "60,100,8 east insert, 1000 mB per operation every 20 ticks, priority 0"
expect_info 57 100 8 "channel 0 57,100,8 west extract, 1000 mB per operation"
read -r c_held0 c_ops0 c_tick0 <<< "$(snap_energy 57 100 9)"
[ "$c_held0" = 0 ] || fail "the fluid controller was not at 0 FE before the window ($c_held0)"
# An 88 FE window is exactly 4 due operations: 80 paid ticks at 1 FE plus
# 4 operations at 2 FE (one operation every 20 ticks at the default speed,
# 1,000 mB per operation at the default rate). Burn it to a frozen 0 and
# snapshot the frozen state, as H does.
charge_xnet 57 100 9 88
drain_frozen 57 100 9
read -r c_held1 c_ops1 c_tick1 <<< "$(snap_energy 57 100 9)"
read -r src1 srcf1 src_t1 <<< "$(snap_rancher 56 100 8)"
read -r sink1 sinkf1 sink_t1 <<< "$(snap_rancher 61 100 8)"
ops_delta=$(( c_ops1 - c_ops0 ))
moved_src=$(( src0 - src1 ))
moved_sink=$(( sink1 - sink0 ))
expected_moved=$(( 1000 * ops_delta ))
tick_cost=$(( 88 - 2 * ops_delta ))
echo "  window: $ops_delta paid fluid operation(s) at 1000 mB per operation: source lost $moved_src mB, sink gained $moved_sink mB, expected $expected_moved; buffer 0 + 88 charge - ($tick_cost*1 + $ops_delta*2) = $(( 88 - tick_cost - 2 * ops_delta )) (held $c_held1)"
if [ "$SELFTEST" = fluidchannel ]; then
    fail "SELFTEST: the fluid channel moved $moved_sink mB into the sink (source lost $moved_src mB) in $ops_delta paid operations at 1000 mB per operation, so the check is alive"
fi
[ "$ops_delta" = 4 ] || fail "the 88 FE window paid $ops_delta fluid operations, expected exactly 4"
[ "$tick_cost" = 80 ] || fail "the 88 FE window paid $tick_cost channel ticks, expected exactly 80"
[ "$moved_src" = "$expected_moved" ] || fail "the source lost $moved_src mB in $ops_delta paid operations at 1000 mB per operation, expected $expected_moved"
[ "$moved_sink" = "$expected_moved" ] || fail "the sink gained $moved_sink mB in $ops_delta paid operations at 1000 mB per operation, expected $expected_moved"
[ "$moved_src" = "$moved_sink" ] || fail "transport was not conserved: source lost $moved_src mB, sink gained $moved_sink mB"
[ "$srcf1" = "industrialforegoing:milk" ] || fail "the source fluid changed in transport ($srcf1)"
[ "$sinkf1" = "industrialforegoing:milk" ] || fail "the sink fluid was not the transported milk ($sinkf1)"
[ "$c_held1" = 0 ] || fail "the controller buffer did not end the window at 0 FE ($c_held1)"

echo "== Q2: a drained source stops the sink; reseeding resumes exactly =="
# Frozen at buffer 0: set the source to exactly 250 mB and let a 200 FE
# window drain it: the first due operation moves 250 (its rate capped by
# what the source holds), then the sink stops at the drained source.
say "industrialforegoing milk 56 100 8 250"
ctl wait 3 >/dev/null
read -r src0 srcf0 src_t0 <<< "$(snap_rancher 56 100 8)"
read -r sink0 sinkf0 sink_t0 <<< "$(snap_rancher 61 100 8)"
[ "$src0" = 250 ] || fail "the source was not set to the known 250 mB ($src0)"
charge_xnet 57 100 9 200
drain_frozen 57 100 9
read -r src1 srcf1 src_t1 <<< "$(snap_rancher 56 100 8)"
read -r sink1 sinkf1 sink_t1 <<< "$(snap_rancher 61 100 8)"
echo "  drained window: source $src0 -> $src1 mB, sink gained $(( sink1 - sink0 )) mB"
[ "$src1" = 0 ] || fail "the source did not drain to 0 mB ($src1)"
[ $(( sink1 - sink0 )) = 250 ] || fail "the sink gained $(( sink1 - sink0 )) mB from a 250 mB source, expected exactly 250"
ctl wait 20 >/dev/null
read -r sink2 sinkf2 sink_t2 <<< "$(snap_rancher 61 100 8)"
[ "$sink2" = "$sink1" ] || fail "the sink kept gaining at a drained source ($sink1 -> $sink2 mB)"
echo "  sink stopped at $sink2 mB with the source drained"
# Reseed the source through its own setter and watch movement resume exactly.
say "industrialforegoing milk 56 100 8 1000"
ctl wait 3 >/dev/null
read -r src0 srcf0 src_t0 <<< "$(snap_rancher 56 100 8)"
read -r sink0 sinkf0 sink_t0 <<< "$(snap_rancher 61 100 8)"
[ "$src0" = 1000 ] || fail "the reseed did not store 1000 mB in the source ($src0)"
charge_xnet 57 100 9 44
drain_frozen 57 100 9
read -r src1 srcf1 src_t1 <<< "$(snap_rancher 56 100 8)"
read -r sink1 sinkf1 sink_t1 <<< "$(snap_rancher 61 100 8)"
echo "  reseeded window: source $src0 -> $src1 mB, sink gained $(( sink1 - sink0 )) mB"
[ "$src1" = 0 ] || fail "the reseeded source did not drain again ($src1 mB left)"
[ $(( sink1 - sink0 )) = 1000 ] || fail "movement did not resume exactly after reseeding (sink gained $(( sink1 - sink0 )) mB)"

echo "== Q3: a fluid channel round-robins by default and its speed is settable =="
# A fresh lane: source rancher(8,5) - connector(9,5) - cable(10,5) - cable(11,5)
# - connector(12,5) - rancher A(13,5), with a branch cable(10,4) - cable(10,3)
# - connector(10,2) - rancher B(10,1); controller(9,4) on connector (9,5).
# A new fluid channel is ROUNDROBIN by the jar's default
# (`FluidChannelSettings.java:49`), so four paid operations split evenly
# across the two sinks; PRIORITY fills one; and the fluid speed setter slows
# the extractor from one operation every 20 ticks to one every 40.
block_at 8 5 industrialforegoing:animal_rancher
block_at 9 5 xnet:connector
block_at 10 5 xnet:netcable
block_at 11 5 xnet:netcable
block_at 12 5 xnet:connector
block_at 13 5 industrialforegoing:animal_rancher
block_at 10 4 xnet:netcable
block_at 10 3 xnet:netcable
block_at 10 2 xnet:connector
block_at 10 1 industrialforegoing:animal_rancher
block_at 9 4 xnet:controller
ctl wait 8
state=$(ctl block 8 100 5 | jq -r '.state // .name // "unknown"')
case "$state" in industrialforegoing:animal_rancher*) ;; *) fail "the Q3 source rancher did not register: $state" ;; esac
state=$(ctl block 13 100 5 | jq -r '.state // .name // "unknown"')
case "$state" in industrialforegoing:animal_rancher*) ;; *) fail "the Q3 sink A rancher did not register: $state" ;; esac
state=$(ctl block 10 100 1 | jq -r '.state // .name // "unknown"')
case "$state" in industrialforegoing:animal_rancher*) ;; *) fail "the Q3 sink B rancher did not register: $state" ;; esac
say "industrialforegoing milk 8 100 5 8000"
ctl wait 3 >/dev/null
read -r src0 srcf0 src_t0 <<< "$(snap_rancher 8 100 5)"
read -r a0 af0 a_t0 <<< "$(snap_rancher 13 100 5)"
read -r b0 bf0 b_t0 <<< "$(snap_rancher 10 100 1)"
echo "  Q3 source known mB: $src0 (parsed, $srcf0), sink A $a0, sink B $b0"
[ "$src0" = 8000 ] || fail "the Q3 source did not hold the known 8000 mB ($src0)"
[ "$a0" = 0 ] || fail "the Q3 sink A was not empty ($a0 mB)"
[ "$b0" = 0 ] || fail "the Q3 sink B was not empty ($b0 mB)"
# Entries added while the controller buffer is 0: nothing can move yet.
say "xnet channel 9 100 4 0 fluid"
ctl wait 2 >/dev/null
say "xnet connector 9 100 4 0 12 100 5 east ins"
ctl wait 2 >/dev/null
say "xnet connector 9 100 4 0 10 100 2 north ins"
ctl wait 2 >/dev/null
say "xnet connector 9 100 4 0 9 100 5 west ext"
ctl wait 3 >/dev/null
expect_info 9 100 4 "channel 0 fluid, 3 connector(s), roundrobin"
expect_info 9 100 4 "9,100,5 west extract, 1000 mB per operation every 20 ticks, priority 0"
expect_info 9 100 4 "12,100,5 east insert, 1000 mB per operation every 20 ticks, priority 0"
expect_info 9 100 4 "10,100,2 north insert, 1000 mB per operation every 20 ticks, priority 0"
read -r c_held0 c_ops0 c_tick0 <<< "$(snap_energy 9 100 4)"
[ "$c_held0" = 0 ] || fail "the Q3 controller was not at 0 FE before the window ($c_held0)"
# 88 FE is exactly four due operations at the 20-tick default: 80 paid ticks
# at 1 FE plus 4 operations at 2 FE. Round robin rotates the two sinks, so
# each accepts exactly two operations' worth.
charge_xnet 9 100 4 88
drain_frozen 9 100 4
read -r c_held1 c_ops1 c_tick1 <<< "$(snap_energy 9 100 4)"
read -r src1 srcf1 src_t1 <<< "$(snap_rancher 8 100 5)"
read -r a1 af1 a_t1 <<< "$(snap_rancher 13 100 5)"
read -r b1 bf1 b_t1 <<< "$(snap_rancher 10 100 1)"
rr_ops=$(( c_ops1 - c_ops0 ))
rr_src=$(( src0 - src1 ))
rr_a=$(( a1 - a0 ))
rr_b=$(( b1 - b0 ))
echo "  roundrobin window: $rr_ops paid operation(s): source lost $rr_src mB, sink A gained $rr_a mB, sink B gained $rr_b mB"
if [ "$SELFTEST" = fluidroundrobin ]; then
    fail "SELFTEST: the roundrobin fluid channel split $rr_a/$rr_b mB across two sinks in $rr_ops paid operations, so the check is alive"
fi
[ "$rr_ops" = 4 ] || fail "the 88 FE window paid $rr_ops fluid operations, expected exactly 4"
[ "$rr_a" = 2000 ] || fail "round robin put $rr_a mB into sink A, expected exactly 2000 (an even split)"
[ "$rr_b" = 2000 ] || fail "round robin put $rr_b mB into sink B, expected exactly 2000 (an even split)"
[ "$rr_src" = $(( rr_a + rr_b )) ] || fail "transport was not conserved: source lost $rr_src mB, sinks gained $(( rr_a + rr_b )) mB"
[ "$af1" = "industrialforegoing:milk" ] || fail "sink A's fluid was not milk ($af1)"
[ "$bf1" = "industrialforegoing:milk" ] || fail "sink B's fluid was not milk ($bf1)"
[ "$c_held1" = 0 ] || fail "the Q3 controller did not end the window at 0 FE ($c_held1)"
echo "== Q3b: priority mode fills one sink instead =="
say "xnet mode 9 100 4 0 priority"
ctl wait 2 >/dev/null
expect_info 9 100 4 "channel 0 fluid, 3 connector(s), priority"
read -r a0 af0 a_t0 <<< "$(snap_rancher 13 100 5)"
read -r b0 bf0 b_t0 <<< "$(snap_rancher 10 100 1)"
read -r c_held0 c_ops0 c_tick0 <<< "$(snap_energy 9 100 4)"
[ "$c_held0" = 0 ] || fail "the Q3 controller was not at 0 FE before the priority window ($c_held0)"
charge_xnet 9 100 4 88
drain_frozen 9 100 4
read -r c_held1 c_ops1 c_tick1 <<< "$(snap_energy 9 100 4)"
read -r a1 af1 a_t1 <<< "$(snap_rancher 13 100 5)"
read -r b1 bf1 b_t1 <<< "$(snap_rancher 10 100 1)"
pr_ops=$(( c_ops1 - c_ops0 ))
pr_a=$(( a1 - a0 ))
pr_b=$(( b1 - b0 ))
echo "  priority window: $pr_ops paid operation(s): sink A gained $pr_a mB, sink B gained $pr_b mB"
[ "$pr_ops" = 4 ] || fail "the 88 FE priority window paid $pr_ops fluid operations, expected exactly 4"
# Equal priorities: the lower block position sorts first, so B takes all.
[ "$pr_b" = 4000 ] || fail "priority put $pr_b mB into sink B, expected all 4000"
[ "$pr_a" = 0 ] || fail "priority leaked $pr_a mB into the second sink"
echo "== Q3c: /xnet speed sets a fluid extractor's interval =="
say "xnet mode 9 100 4 0 roundrobin"
ctl wait 2 >/dev/null
say "xnet speed 9 100 4 0 9 100 5 west 40"
ctl wait 2 >/dev/null
expect_info 9 100 4 "9,100,5 west extract, 1000 mB per operation every 40 ticks"
# The two windows above drained the source; seed exactly one operation's worth.
say "industrialforegoing milk 8 100 5 1000"
ctl wait 3 >/dev/null
read -r src0 srcf0 src_t0 <<< "$(snap_rancher 8 100 5)"
[ "$src0" = 1000 ] || fail "the Q3 source was not reseeded to the known 1000 mB ($src0)"
read -r a0 af0 a_t0 <<< "$(snap_rancher 13 100 5)"
read -r b0 bf0 b_t0 <<< "$(snap_rancher 10 100 1)"
read -r c_held0 c_ops0 c_tick0 <<< "$(snap_energy 9 100 4)"
[ "$c_held0" = 0 ] || fail "the Q3 controller was not at 0 FE before the speed window ($c_held0)"
# 44 FE is exactly one operation at the 40-tick interval: 42 paid ticks at
# 1 FE plus 2 FE, where a second due operation within the window cannot be
# paid. At the default 20 ticks the same window pays two.
charge_xnet 9 100 4 44
drain_frozen 9 100 4
read -r c_held1 c_ops1 c_tick1 <<< "$(snap_energy 9 100 4)"
read -r a1 af1 a_t1 <<< "$(snap_rancher 13 100 5)"
read -r b1 bf1 b_t1 <<< "$(snap_rancher 10 100 1)"
sp_ops=$(( c_ops1 - c_ops0 ))
sp_a=$(( a1 - a0 ))
sp_b=$(( b1 - b0 ))
sp_sinks=$(( (sp_a > 0) + (sp_b > 0) ))
echo "  speed-40 window: $sp_ops paid operation(s): sink A gained $sp_a mB, sink B gained $sp_b mB"
[ "$sp_ops" = 1 ] || fail "the 44 FE window at speed 40 paid $sp_ops operations, expected exactly 1"
[ $(( sp_a + sp_b )) = 1000 ] || fail "the speed-40 window moved $(( sp_a + sp_b )) mB, expected exactly 1000 (one operation)"
[ "$sp_sinks" = 1 ] || fail "the speed-40 window filled $sp_sinks sinks, expected exactly one"
echo "== Q4: the fluid filter and the minmax stock level =="
# A fresh lane: source(14,8) - connector(15,8) - cable(16,8) - cable(17,8)
# - connector(18,8) - sink A(19,8), branch cable(16,7) - cable(16,6) -
# connector(16,5) - sink B(16,4); controller(15,7) on connector (15,8).
# The filter is upstream's matcher (`FluidConnectorSettings.java:209-217`):
# naming the fluid the source holds keeps transport; naming one it does not
# hold moves exactly 0 mB (the 2 FE operation cost is paid before the
# match, `FluidChannelSettings.java:141-157`). The minmax stock level is
# counted on the matcher's total (`:296-304`): 5000 on the extractor keeps
# exactly 5000 of an 8000 mB source (`:149-157`), and 500 on both inserters
# stocks each sink to exactly 500 (`:272-294`).
block_at 14 8 industrialforegoing:animal_rancher
block_at 15 8 xnet:connector
block_at 16 8 xnet:netcable
block_at 17 8 xnet:netcable
block_at 18 8 xnet:connector
block_at 19 8 industrialforegoing:animal_rancher
block_at 16 7 xnet:netcable
block_at 16 6 xnet:netcable
block_at 16 5 xnet:connector
block_at 16 4 industrialforegoing:animal_rancher
block_at 15 7 xnet:controller
ctl wait 8
for pos in "14 8" "19 8" "16 4"; do
    set -- $pos
    state=$(ctl block "$1" 100 "$2" | jq -r '.state // .name // "unknown"')
    case "$state" in industrialforegoing:animal_rancher*) ;; *) fail "the Q4 rancher at $1,100,$2 did not register: $state" ;; esac
done
say "industrialforegoing milk 14 100 8 8000"
ctl wait 3 >/dev/null
read -r src0 srcf0 src_t0 <<< "$(snap_rancher 14 100 8)"
[ "$src0" = 8000 ] || fail "the Q4 source did not hold the known 8000 mB ($src0)"
[ "$srcf0" = "industrialforegoing:milk" ] || fail "the Q4 source fluid was not milk ($srcf0)"
# Entries added while the controller buffer is 0: nothing can move yet.
say "xnet channel 15 100 7 0 fluid"
ctl wait 2 >/dev/null
say "xnet connector 15 100 7 0 18 100 8 east ins"
ctl wait 2 >/dev/null
say "xnet connector 15 100 7 0 16 100 5 north ins"
ctl wait 2 >/dev/null
say "xnet connector 15 100 7 0 15 100 8 west ext"
ctl wait 3 >/dev/null
expect_info 15 100 7 "channel 0 fluid, 3 connector(s)"
echo "== Q4a: a filter naming the source's fluid keeps the channel moving =="
say "xnet filter 15 100 7 0 15 100 8 west industrialforegoing:milk"
ctl wait 2 >/dev/null
expect_info 15 100 7 "15,100,8 west extract, 1000 mB per operation every 20 ticks, priority 0, filter industrialforegoing:milk"
read -r a0 af0 a_t0 <<< "$(snap_rancher 19 100 8)"
read -r b0 bf0 b_t0 <<< "$(snap_rancher 16 100 4)"
read -r src0 srcf0 src_t0 <<< "$(snap_rancher 14 100 8)"
read -r c_held0 c_ops0 c_tick0 <<< "$(snap_energy 15 100 7)"
[ "$c_held0" = 0 ] || fail "the Q4 controller was not at 0 FE before the matching-filter window ($c_held0)"
charge_xnet 15 100 7 88
drain_frozen 15 100 7
read -r c_held1 c_ops1 c_tick1 <<< "$(snap_energy 15 100 7)"
read -r src1 srcf1 src_t1 <<< "$(snap_rancher 14 100 8)"
read -r a1 af1 a_t1 <<< "$(snap_rancher 19 100 8)"
read -r b1 bf1 b_t1 <<< "$(snap_rancher 16 100 4)"
f_ops=$(( c_ops1 - c_ops0 ))
f_src=$(( src0 - src1 ))
f_got=$(( (a1 - a0) + (b1 - b0) ))
echo "  matching-filter window: $f_ops paid operation(s): source lost $f_src mB, sinks gained $f_got mB"
[ "$f_ops" = 4 ] || fail "the 88 FE filter window paid $f_ops fluid operations, expected exactly 4"
[ "$f_src" = 4000 ] || fail "the matching filter moved $f_src mB from the source, expected exactly 4000"
[ "$f_got" = 4000 ] || fail "the matching filter put $f_got mB into the sinks, expected exactly 4000"
echo "== Q4b: a filter for a fluid the source does not hold moves exactly 0 mB =="
say "xnet filter 15 100 7 0 15 100 8 west minecraft:water"
ctl wait 2 >/dev/null
expect_info 15 100 7 "15,100,8 west extract, 1000 mB per operation every 20 ticks, priority 0, filter minecraft:water"
read -r a0 af0 a_t0 <<< "$(snap_rancher 19 100 8)"
read -r b0 bf0 b_t0 <<< "$(snap_rancher 16 100 4)"
read -r src0 srcf0 src_t0 <<< "$(snap_rancher 14 100 8)"
read -r c_held0 c_ops0 c_tick0 <<< "$(snap_energy 15 100 7)"
[ "$c_held0" = 0 ] || fail "the Q4 controller was not at 0 FE before the nonmatching-filter window ($c_held0)"
charge_xnet 15 100 7 88
drain_frozen 15 100 7
read -r c_held1 c_ops1 c_tick1 <<< "$(snap_energy 15 100 7)"
read -r src1 srcf1 src_t1 <<< "$(snap_rancher 14 100 8)"
read -r a1 af1 a_t1 <<< "$(snap_rancher 19 100 8)"
read -r b1 bf1 b_t1 <<< "$(snap_rancher 16 100 4)"
n_ops=$(( c_ops1 - c_ops0 ))
n_src=$(( src0 - src1 ))
n_got=$(( (a1 - a0) + (b1 - b0) ))
echo "  nonmatching-filter window: $n_ops paid operation(s): source lost $n_src mB, sinks gained $n_got mB"
[ "$n_ops" = 4 ] || fail "the nonmatching filter window paid $n_ops operations, expected exactly 4 (the cost is paid before the match)"
[ "$n_src" = 0 ] || fail "the nonmatching filter moved $n_src mB from the source, expected exactly 0"
[ "$n_got" = 0 ] || fail "the nonmatching filter delivered $n_got mB to the sinks, expected exactly 0"
echo "== Q4c: minmax 5000 on the extractor keeps exactly 5000 mB =="
say "xnet filter 15 100 7 0 15 100 8 west -"
ctl wait 2 >/dev/null
say "xnet minmax 15 100 7 0 15 100 8 west 5000"
ctl wait 2 >/dev/null
expect_info 15 100 7 "15,100,8 west extract, 1000 mB per operation every 20 ticks, priority 0, filter all, minmax 5000"
say "industrialforegoing milk 14 100 8 8000"
ctl wait 3 >/dev/null
read -r src0 srcf0 src_t0 <<< "$(snap_rancher 14 100 8)"
[ "$src0" = 8000 ] || fail "the Q4 source was not reseeded to the known 8000 mB ($src0)"
read -r a0 af0 a_t0 <<< "$(snap_rancher 19 100 8)"
read -r b0 bf0 b_t0 <<< "$(snap_rancher 16 100 4)"
read -r c_held0 c_ops0 c_tick0 <<< "$(snap_energy 15 100 7)"
[ "$c_held0" = 0 ] || fail "the Q4 controller was not at 0 FE before the minmax window ($c_held0)"
charge_xnet 15 100 7 88
drain_frozen 15 100 7
read -r c_held1 c_ops1 c_tick1 <<< "$(snap_energy 15 100 7)"
read -r src1 srcf1 src_t1 <<< "$(snap_rancher 14 100 8)"
read -r a1 af1 a_t1 <<< "$(snap_rancher 19 100 8)"
read -r b1 bf1 b_t1 <<< "$(snap_rancher 16 100 4)"
m_ops=$(( c_ops1 - c_ops0 ))
m_got=$(( (a1 - a0) + (b1 - b0) ))
echo "  minmax window: $m_ops paid operation(s): source kept $src1 mB of $src0, sinks gained $m_got mB"
if [ "$SELFTEST" = fluidfilter ]; then
    fail "SELFTEST: minmax 5000 kept $src1 mB of the 8000 mB source after $m_ops paid operation(s), so the check is alive"
fi
[ "$m_ops" = 4 ] || fail "the minmax window paid $m_ops operations, expected exactly 4"
[ "$src1" = 5000 ] || fail "minmax 5000 kept $src1 mB, expected exactly 5000"
[ "$m_got" = 3000 ] || fail "minmax 5000 delivered $m_got mB, expected exactly 3000"
echo "== Q4d: minmax on the inserters stocks each sink to the count =="
say "xnet minmax 15 100 7 0 15 100 8 west -"
ctl wait 2 >/dev/null
say "industrialforegoing milk 19 100 8 0"
say "industrialforegoing milk 16 100 4 0"
ctl wait 2 >/dev/null
say "xnet minmax 15 100 7 0 18 100 8 east 500"
ctl wait 2 >/dev/null
say "xnet minmax 15 100 7 0 16 100 5 north 500"
ctl wait 2 >/dev/null
expect_info 15 100 7 "18,100,8 east insert, 1000 mB per operation every 20 ticks, priority 0, filter all, minmax 500"
read -r src0 srcf0 src_t0 <<< "$(snap_rancher 14 100 8)"
read -r a0 af0 a_t0 <<< "$(snap_rancher 19 100 8)"
read -r b0 bf0 b_t0 <<< "$(snap_rancher 16 100 4)"
read -r c_held0 c_ops0 c_tick0 <<< "$(snap_energy 15 100 7)"
[ "$c_held0" = 0 ] || fail "the Q4 controller was not at 0 FE before the sink-minmax window ($c_held0)"
charge_xnet 15 100 7 88
drain_frozen 15 100 7
read -r a1 af1 a_t1 <<< "$(snap_rancher 19 100 8)"
read -r b1 bf1 b_t1 <<< "$(snap_rancher 16 100 4)"
s_a=$(( a1 - a0 ))
s_b=$(( b1 - b0 ))
echo "  sink minmax window: sink A gained $s_a mB, sink B gained $s_b mB (both minmax 500)"
[ "$s_a" = 500 ] || fail "sink A's minmax 500 stocked it to $s_a mB, expected exactly 500"
[ "$s_b" = 500 ] || fail "sink B's minmax 500 stocked it to $s_b mB, expected exactly 500"
else
echo "  BLOCKED(parent-pin): fluid legs Q/Q2/Q3/Q4 skipped — the industrialforegoing rancher did not register in this game (sibling package pins 11cd443, game at 7ec3f5b)"
fi



# The logic legs R..AO read their sink back through integrateddynamics'
# reader cable (a sibling package). When it cannot register in this game (a
# pin mismatch, as the energy/fluid legs' BLOCKED records), skip them with a
# recorded line instead of aborting the run; AP needs no sibling.
block_at 55 0 "integrateddynamics:cable[part_east=writer]" >/dev/null
ctl wait 4 >/dev/null
if ctl block 55 100 0 | grep -q 'integrateddynamics:cable'; then
ID_OK=1
echo "== R: the logic channel thresholds a boolean (sink = redstoneOut, never the source) =="
# variablestore(54,0) - ID cable[part_east=writer](55,0) - connector(56,0) -
# cable(57,0) - cable(58,0) - connector(59,0) - ID cable[part_west=reader](60,0);
# controller(56,1) on connector (56,0). The store seeds the source cable's
# network a known level exact; the writer emits it toward the sensor side.
block_at 54 0 integrateddynamics:variablestore
block_at 55 0 "integrateddynamics:cable[part_east=writer]"
block_at 56 0 xnet:connector
block_at 57 0 xnet:netcable
block_at 58 0 xnet:netcable
block_at 59 0 xnet:connector
block_at 60 0 "integrateddynamics:cable[part_west=reader]"
block_at 56 1 xnet:controller
ctl wait 8
for pos in "56 0" "59 0"; do
    set -- $pos
    state=$(ctl block "$1" 100 "$2" | jq -r '.state // .name // "unknown"')
    case "$state" in xnet:connector*) ;; *) fail "the connector at $1,100,$2 did not register: $state" ;; esac
done
state=$(ctl block 55 100 0 | jq -r '.state // .name // "unknown"')
echo "  source cable at 55,100,0: $state"
case "$state" in integrateddynamics:cable*) ;; *) fail "the source cable did not register in the four-native game: $state" ;; esac
state=$(ctl block 60 100 0 | jq -r '.state // .name // "unknown"')
echo "  sink cable at 60,100,0: $state"
case "$state" in integrateddynamics:cable*) ;; *) fail "the sink cable did not register: $state" ;; esac
id_variable 54 100 0 12
ctl wait 20 >/dev/null
src_cable=$(id_cable_value 55 100 0)
src_probe=$(id_probe 56 100 0)
echo "  source known level: $src_probe (parsed probe at the sensor connector; cable value $src_cable)"
[ "$src_cable" = 12 ] || fail "the source cable value is $src_cable, expected the seeded 12"
[ "$src_probe" = 12 ] || fail "the probe at the sensor connector reads $src_probe, expected the seeded 12"
sink0=$(id_cable_value 60 100 0)
echo "  sink before the channel: $sink0"
[ "$sink0" = 0 ] || fail "the sink was not dark before the channel ($sink0)"
# Both entries are added while the controller buffer is 0, so no tick can
# pay (and nothing can emit) before the window: sensor gt 5 on the west
# side of (56,0), DIRECT output configured 7 on the east side of (59,0).
say "xnet channel 56 100 1 0 logic"
ctl wait 2 >/dev/null
say "xnet connector 56 100 1 0 56 100 0 west sensor"
ctl wait 2 >/dev/null
say "xnet threshold 56 100 1 0 56 100 0 west 5"
ctl wait 2 >/dev/null
say "xnet connector 56 100 1 0 59 100 0 east output"
ctl wait 2 >/dev/null
say "xnet redstoneout 56 100 1 0 59 100 0 east 7"
ctl wait 3 >/dev/null
expect_info 56 100 1 "channel 0 logic, 2 connector(s)"
expect_info 56 100 1 "56,100,0 west sensor rs gt 5"
expect_info 56 100 1 "59,100,0 east output 7 direct"
expect_info 59 100 0 "channel 0 59,100,0 east output 7 direct"
read -r c_held0 c_ops0 c_tick0 <<< "$(snap_energy 56 100 1)"
[ "$c_held0" = 0 ] || fail "the logic controller was not at 0 FE before the window ($c_held0)"
[ "$c_ops0" = 0 ] || fail "the logic controller already counted $c_ops0 paid operations"
# A 50 FE window is exactly 50 paid logic ticks at 1 FE/tick and no
# operation cost: two snapshots inside the window prove the rate (drop ==
# tick delta x 1) with the paid-operation counter unmoved.
charge_xnet 56 100 1 50
read -r c_heldA c_opsA c_tickA <<< "$(snap_energy 56 100 1)"
ctl wait 10 >/dev/null
read -r c_heldB c_opsB c_tickB <<< "$(snap_energy 56 100 1)"
rate_drop=$(( c_heldA - c_heldB ))
rate_ticks=$(( c_tickB - c_tickA ))
echo "  window rate: buffer $c_heldA -> $c_heldB FE over $rate_ticks ticks (drop $rate_drop FE at 1 FE/tick), $c_opsB paid operation(s)"
[ "$c_opsB" = "$c_opsA" ] || fail "the paid-operation counter moved during logic ticks ($c_opsA -> $c_opsB)"
[ "$rate_ticks" -gt 0 ] || fail "the two window snapshots read the same tick ($c_tickA)"
[ "$rate_drop" = "$rate_ticks" ] || fail "the buffer dropped $rate_drop FE over $rate_ticks ticks, expected exactly 1 FE a tick"
[ "$c_heldB" -gt 0 ] || fail "the window buffer emptied inside $rate_ticks ticks (a lump cost, not 1 FE a tick)"
drain_frozen 56 100 1
read -r c_held1 c_ops1 c_tick1 <<< "$(snap_energy 56 100 1)"
[ "$c_held1" = 0 ] || fail "the logic controller buffer did not end the window at 0 FE ($c_held1)"
[ "$c_ops1" = "$c_ops0" ] || fail "logic transport paid operations ($c_ops0 -> $c_ops1), expected no operation cost"
sink1=""
for _ in $(seq 1 10); do
    sink1=$(id_cable_value 60 100 0)
    [ "$sink1" = 7 ] && break
    ctl wait 10 >/dev/null
done
echo "  sink parsed level above threshold: $sink1 (configured redstoneOut 7; source level 12)"
if [ "$SELFTEST" = logicchannel ]; then
    fail "SELFTEST: the logic channel drove the sink to parsed level $sink1 (configured redstoneOut 7, source level 12 over threshold gt 5), so the check is alive"
fi
[ "$sink1" = 7 ] || fail "the sink parsed level is $sink1, expected the configured redstoneOut 7 (not the source level 12)"

echo "== R2: below threshold the sink falls to 0; restoring resumes =="
# Frozen at buffer 0: drop the source to 3 (under gt 5), then any paid tick
# drives the output to 0.
id_variable 54 100 0 3
ctl wait 20 >/dev/null
src_below=$(id_probe 56 100 0)
echo "  source below threshold: $src_below (parsed probe)"
[ "$src_below" = 3 ] || fail "the probe reads $src_below after seeding 3, expected 3"
charge_xnet 56 100 1 10
drain_frozen 56 100 1
sink2=""
for _ in $(seq 1 10); do
    sink2=$(id_cable_value 60 100 0)
    [ "$sink2" = 0 ] && break
    ctl wait 10 >/dev/null
done
echo "  sink parsed level below threshold: $sink2"
[ "$sink2" = 0 ] || fail "the sink parsed level is $sink2 below threshold, expected 0"
read -r c_held2 c_ops2 c_tick2 <<< "$(snap_energy 56 100 1)"
[ "$c_ops2" = "$c_ops0" ] || fail "logic transport paid operations below threshold ($c_ops0 -> $c_ops2)"
# Restore the source above threshold: the sink resumes at redstoneOut.
id_variable 54 100 0 12
ctl wait 20 >/dev/null
src_back=$(id_probe 56 100 0)
[ "$src_back" = 12 ] || fail "the probe reads $src_back after restoring 12, expected 12"
charge_xnet 56 100 1 10
drain_frozen 56 100 1
sink3=""
for _ in $(seq 1 10); do
    sink3=$(id_cable_value 60 100 0)
    [ "$sink3" = 7 ] && break
    ctl wait 10 >/dev/null
done
echo "  sink parsed level restored: $sink3 (source level $src_back)"
[ "$sink3" = 7 ] || fail "the sink parsed level is $sink3 on restore, expected the configured redstoneOut 7"
read -r c_held3 c_ops3 c_tick3 <<< "$(snap_energy 56 100 1)"
[ "$c_ops3" = "$c_ops0" ] || fail "logic transport paid operations on restore ($c_ops0 -> $c_ops3)"

echo "== AL: the logic channel's energy sensor thresholds a flux storage's FE =="
# Logic fixture: flux storage(21,9) - connector(22,9) [sensor west] -
# cable(23,9) - cable(24,9) - connector(25,9) [output east] -
# ID cable[part_west=reader](26,9); controller(22,8) on the sensor
# connector. The sensor in the jar's ENERGY mode reads the FE stored in
# the block behind it (`RSSensor.java:171-175`, the ENERGY capability's
# amount, `EnergyChannelSettings.java:204-219`) and thresholds it with the
# same operator/amount as the RS mode; a true sensor drives the DIRECT
# output to its configured redstoneOut, a false one to 0
# (`LogicChannelSettings.java:103-110,129`), parsed back from the reader
# cable.
block_at 21 9 fluxnetworks:basic_flux_storage
block_at 22 9 xnet:connector
block_at 23 9 xnet:netcable
block_at 24 9 xnet:netcable
block_at 25 9 xnet:connector
block_at 26 9 "integrateddynamics:cable[part_west=reader]"
block_at 22 8 xnet:controller
ctl wait 8
state=$(ctl block 21 100 9 | jq -r '.state // .name // "unknown"')
echo "  flux storage at 21,100,9: $state"
if [ "${FLUX_OK:-0}" = 1 ]; then
    case "$state" in fluxnetworks:*storage*) ;; *) fail "the energy sensor's flux storage did not register: $state" ;; esac
    state=$(ctl block 26 100 9 | jq -r '.state // .name // "unknown"')
    echo "  reader cable at 26,100,9: $state"
    case "$state" in integrateddynamics:cable*) ;; *) fail "the energy sensor's reader cable did not register: $state" ;; esac
    say "fluxnetworks network 50 21 100 9"
    ctl wait 2 >/dev/null
    say "fluxnetworks energy 1000 21 100 9"
    ctl wait 3 >/dev/null
    read -r al_fe al_fe_t <<< "$(snap_flux 21 100 9)"
    echo "  flux storage holds $al_fe FE"
    [ "$al_fe" = 1000 ] || fail "the flux storage did not hold the known 1000 FE ($al_fe)"
    say "xnet channel 22 100 8 0 logic"
    ctl wait 2 >/dev/null
    say "xnet connector 22 100 8 0 22 100 9 west sensor"
    ctl wait 2 >/dev/null
    say "xnet sensormode 22 100 8 0 22 100 9 west energy"
    ctl wait 2 >/dev/null
    say "xnet operator 22 100 8 0 22 100 9 west gt"
    ctl wait 2 >/dev/null
    say "xnet threshold 22 100 8 0 22 100 9 west 500"
    ctl wait 2 >/dev/null
    say "xnet connector 22 100 8 0 25 100 9 east output"
    ctl wait 2 >/dev/null
    say "xnet redstoneout 22 100 8 0 25 100 9 east 7"
    ctl wait 3 >/dev/null
    expect_info 22 100 8 "channel 0 logic, 2 connector(s)"
    expect_info 22 100 8 "22,100,9 west sensor energy gt 500"
    expect_info 22 100 8 "25,100,9 east output 7 direct"
    charge_xnet 22 100 8 50
    drain_frozen 22 100 8
    al_sink1=""
    for _ in $(seq 1 10); do
        al_sink1=$(id_cable_value 26 100 9)
        [ "$al_sink1" = 7 ] && break
        ctl wait 10 >/dev/null
    done
    echo "  energy sensor over the threshold: sink parsed level $al_sink1 (storage $al_fe FE, gt 500, configured redstoneOut 7)"
    if [ "$SELFTEST" = logicsenergy ]; then
        fail "SELFTEST: the energy sensor drove the sink to parsed level $al_sink1 (flux storage $al_fe FE over threshold gt 500, configured redstoneOut 7), so the check is alive"
    fi
    [ "$al_sink1" = 7 ] || fail "the energy sensor's sink parsed level is $al_sink1, expected the configured redstoneOut 7"
    # Raise the threshold above the stored amount: the sensor reads false and
    # the output falls to 0 (the differential inside one passing run).
    say "xnet threshold 22 100 8 0 22 100 9 west 1500"
    ctl wait 2 >/dev/null
    charge_xnet 22 100 8 10
    drain_frozen 22 100 8
    al_sink2=""
    for _ in $(seq 1 10); do
        al_sink2=$(id_cable_value 26 100 9)
        [ "$al_sink2" = 0 ] && break
        ctl wait 10 >/dev/null
    done
    echo "  energy sensor under the threshold: sink parsed level $al_sink2 (storage $al_fe FE, gt 1500)"
    [ "$al_sink2" = 0 ] || fail "the energy sensor's sink parsed level is $al_sink2 under the threshold, expected 0"
    # Restore the threshold: the configured level comes back.
    say "xnet threshold 22 100 8 0 22 100 9 west 500"
    ctl wait 2 >/dev/null
    charge_xnet 22 100 8 10
    drain_frozen 22 100 8
    al_sink3=""
    for _ in $(seq 1 10); do
        al_sink3=$(id_cable_value 26 100 9)
        [ "$al_sink3" = 7 ] && break
        ctl wait 10 >/dev/null
    done
    echo "  energy sensor restored: sink parsed level $al_sink3 (storage $al_fe FE, gt 500)"
    [ "$al_sink3" = 7 ] || fail "the energy sensor's sink parsed level is $al_sink3 on restore, expected 7"
else
    echo "  BLOCKED(parent-pin): energy sensor leg skipped - the fluxnetworks storage did not register in this game"
fi

echo "== AM: the logic channel's item sensor counts a chest through its filter =="
# The AL shape with a chest: chest(8,9) - connector(9,9) [sensor west] -
# cable(10,9) - cable(11,9) - connector(12,9) [output east] -
# ID cable[part_west=reader](13,9); controller(9,8) on the sensor
# connector. The sensor in the jar's ITEM mode counts the stacks in the
# container behind it (`RSSensor.java:149-160`, `countItem` `:204-226`)
# through its ghost-slot filter (`:44,154-160`) and thresholds the count
# with the same operator/amount as the RS mode; the reader cable parses the
# output's emitted level back.
block_at 8 9 minecraft:chest
block_at 9 9 xnet:connector
block_at 10 9 xnet:netcable
block_at 11 9 xnet:netcable
block_at 12 9 xnet:connector
block_at 13 9 "integrateddynamics:cable[part_west=reader]"
block_at 9 8 xnet:controller
ctl wait 8
state=$(ctl block 8 100 9 | jq -r '.state // .name // "unknown"')
echo "  chest at 8,100,9: $state"
case "$state" in minecraft:chest*) ;; *) fail "the item sensor's chest did not register: $state" ;; esac
refill 8 100 9 10
am_have=$(count 8 100 9 minecraft:stone)
echo "  chest holds $am_have stone"
[ "$am_have" = 10 ] || fail "the item sensor's chest holds $am_have stone, expected 10"
say "xnet channel 9 100 8 0 logic"
ctl wait 2 >/dev/null
say "xnet connector 9 100 8 0 9 100 9 west sensor"
ctl wait 2 >/dev/null
say "xnet sensormode 9 100 8 0 9 100 9 west item"
ctl wait 2 >/dev/null
say "xnet operator 9 100 8 0 9 100 9 west gt"
ctl wait 2 >/dev/null
say "xnet threshold 9 100 8 0 9 100 9 west 5"
ctl wait 2 >/dev/null
say "xnet connector 9 100 8 0 12 100 9 east output"
ctl wait 2 >/dev/null
say "xnet redstoneout 9 100 8 0 12 100 9 east 7"
ctl wait 3 >/dev/null
expect_info 9 100 8 "channel 0 logic, 2 connector(s)"
expect_info 9 100 8 "9,100,9 west sensor item gt 5"
expect_info 9 100 8 "12,100,9 east output 7 direct"
charge_xnet 9 100 8 50
drain_frozen 9 100 8
am_sink1=""
for _ in $(seq 1 10); do
    am_sink1=$(id_cable_value 13 100 9)
    [ "$am_sink1" = 7 ] && break
    ctl wait 10 >/dev/null
done
echo "  item sensor over the threshold: sink parsed level $am_sink1 (chest $am_have stone, gt 5, configured redstoneOut 7)"
if [ "$SELFTEST" = logicsitem ]; then
    fail "SELFTEST: the item sensor drove the sink to parsed level $am_sink1 (chest $am_have stone over threshold gt 5, configured redstoneOut 7), so the check is alive"
fi
[ "$am_sink1" = 7 ] || fail "the item sensor's sink parsed level is $am_sink1, expected the configured redstoneOut 7"
# Raise the threshold above the count: the sensor reads false, the output 0.
say "xnet threshold 9 100 8 0 9 100 9 west 15"
ctl wait 2 >/dev/null
charge_xnet 9 100 8 10
drain_frozen 9 100 8
am_sink2=""
for _ in $(seq 1 10); do
    am_sink2=$(id_cable_value 13 100 9)
    [ "$am_sink2" = 0 ] && break
    ctl wait 10 >/dev/null
done
echo "  item sensor under the threshold: sink parsed level $am_sink2 (chest $am_have stone, gt 15)"
[ "$am_sink2" = 0 ] || fail "the item sensor's sink parsed level is $am_sink2 under the threshold, expected 0"
# The filter is the matcher: dirt matches nothing in a stone chest at gt 0 ...
say "xnet threshold 9 100 8 0 9 100 9 west 0"
ctl wait 2 >/dev/null
say "xnet filter 9 100 8 0 9 100 9 west minecraft:dirt"
ctl wait 2 >/dev/null
expect_info 9 100 8 "9,100,9 west sensor item gt 0, filter minecraft:dirt"
charge_xnet 9 100 8 10
drain_frozen 9 100 8
am_sink3=""
for _ in $(seq 1 10); do
    am_sink3=$(id_cable_value 13 100 9)
    [ "$am_sink3" = 0 ] && break
    ctl wait 10 >/dev/null
done
echo "  dirt filter over the stone chest: sink parsed level $am_sink3 (gt 0)"
[ "$am_sink3" = 0 ] || fail "the dirt-filtered item sensor drove $am_sink3, expected 0"
# ... and clearing it counts the stone again (only the filter changed).
say "xnet filter 9 100 8 0 9 100 9 west -"
ctl wait 2 >/dev/null
charge_xnet 9 100 8 10
drain_frozen 9 100 8
am_sink4=""
for _ in $(seq 1 10); do
    am_sink4=$(id_cable_value 13 100 9)
    [ "$am_sink4" = 7 ] && break
    ctl wait 10 >/dev/null
done
echo "  filter cleared: sink parsed level $am_sink4 (chest $am_have stone, gt 0)"
[ "$am_sink4" = 7 ] || fail "the cleared-filter item sensor drove $am_sink4, expected 7"

echo "== AN: the logic channel's fluid sensor counts a rancher tank =="
# The same logic fixture with the rancher's tank: rancher(38,9) -
# connector(39,9) [sensor west] - cable(40,9) - cable(41,9) -
# connector(42,9) [output east] - ID reader(43,9); controller(39,8). The
# sensor in the jar's FLUID mode counts the tanks behind it
# (`RSSensor.java:162-170`, `countFluid` `:228-255`), seeded to a known
# 4,000 mB by the rancher's own milk command and read back parsed.
block_at 38 9 industrialforegoing:animal_rancher
block_at 39 9 xnet:connector
block_at 40 9 xnet:netcable
block_at 41 9 xnet:netcable
block_at 42 9 xnet:connector
block_at 43 9 "integrateddynamics:cable[part_west=reader]"
block_at 39 8 xnet:controller
ctl wait 8
state=$(ctl block 38 100 9 | jq -r '.state // .name // "unknown"')
echo "  rancher at 38,100,9: $state"
case "$state" in industrialforegoing:animal_rancher*) ;; *) fail "the fluid sensor's rancher did not register: $state" ;; esac
say "industrialforegoing milk 38 100 9 4000"
ctl wait 3 >/dev/null
read -r an_mb an_fluid an_t <<< "$(snap_rancher 38 100 9)"
echo "  rancher holds $an_mb mB of $an_fluid"
[ "$an_mb" = 4000 ] || fail "the fluid sensor's rancher did not hold the known 4000 mB ($an_mb)"
[ "$an_fluid" = "industrialforegoing:milk" ] || fail "the fluid sensor's rancher fluid is not milk ($an_fluid)"
say "xnet channel 39 100 8 0 logic"
ctl wait 2 >/dev/null
say "xnet connector 39 100 8 0 39 100 9 west sensor"
ctl wait 2 >/dev/null
say "xnet sensormode 39 100 8 0 39 100 9 west fluid"
ctl wait 2 >/dev/null
say "xnet operator 39 100 8 0 39 100 9 west gt"
ctl wait 2 >/dev/null
say "xnet threshold 39 100 8 0 39 100 9 west 3000"
ctl wait 2 >/dev/null
say "xnet connector 39 100 8 0 42 100 9 east output"
ctl wait 2 >/dev/null
say "xnet redstoneout 39 100 8 0 42 100 9 east 7"
ctl wait 3 >/dev/null
expect_info 39 100 8 "channel 0 logic, 2 connector(s)"
expect_info 39 100 8 "39,100,9 west sensor fluid gt 3000"
expect_info 39 100 8 "42,100,9 east output 7 direct"
charge_xnet 39 100 8 50
drain_frozen 39 100 8
an_sink1=""
for _ in $(seq 1 10); do
    an_sink1=$(id_cable_value 43 100 9)
    [ "$an_sink1" = 7 ] && break
    ctl wait 10 >/dev/null
done
echo "  fluid sensor over the threshold: sink parsed level $an_sink1 (rancher $an_mb mB milk, gt 3000, configured redstoneOut 7)"
if [ "$SELFTEST" = logicsfluid ]; then
    fail "SELFTEST: the fluid sensor drove the sink to parsed level $an_sink1 (rancher $an_mb mB milk over threshold gt 3000, configured redstoneOut 7), so the check is alive"
fi
[ "$an_sink1" = 7 ] || fail "the fluid sensor's sink parsed level is $an_sink1, expected the configured redstoneOut 7"
# Raise the threshold above the tank: 0.
say "xnet threshold 39 100 8 0 39 100 9 west 5000"
ctl wait 2 >/dev/null
charge_xnet 39 100 8 10
drain_frozen 39 100 8
an_sink2=""
for _ in $(seq 1 10); do
    an_sink2=$(id_cable_value 43 100 9)
    [ "$an_sink2" = 0 ] && break
    ctl wait 10 >/dev/null
done
echo "  fluid sensor under the threshold: sink parsed level $an_sink2 (rancher $an_mb mB milk, gt 5000)"
[ "$an_sink2" = 0 ] || fail "the fluid sensor's sink parsed level is $an_sink2 under the threshold, expected 0"
# The filter is the matcher: water matches nothing in a milk tank at gt 0 ...
say "xnet threshold 39 100 8 0 39 100 9 west 0"
ctl wait 2 >/dev/null
say "xnet filter 39 100 8 0 39 100 9 west minecraft:water"
ctl wait 2 >/dev/null
expect_info 39 100 8 "39,100,9 west sensor fluid gt 0, filter minecraft:water"
charge_xnet 39 100 8 10
drain_frozen 39 100 8
an_sink3=""
for _ in $(seq 1 10); do
    an_sink3=$(id_cable_value 43 100 9)
    [ "$an_sink3" = 0 ] && break
    ctl wait 10 >/dev/null
done
echo "  water filter over the milk tank: sink parsed level $an_sink3 (gt 0)"
[ "$an_sink3" = 0 ] || fail "the water-filtered fluid sensor drove $an_sink3, expected 0"
# ... and clearing it counts the milk again.
say "xnet filter 39 100 8 0 39 100 9 west -"
ctl wait 2 >/dev/null
charge_xnet 39 100 8 10
drain_frozen 39 100 8
an_sink4=""
for _ in $(seq 1 10); do
    an_sink4=$(id_cable_value 43 100 9)
    [ "$an_sink4" = 7 ] && break
    ctl wait 10 >/dev/null
done
echo "  filter cleared: sink parsed level $an_sink4 (rancher $an_mb mB milk, gt 0)"
[ "$an_sink4" = 7 ] || fail "the cleared-filter fluid sensor drove $an_sink4, expected 7"

echo "== AO: the logic channel's colour bits and boolean filters =="
# The AL shape with a redstone source: redstone block(70,9) -
# connector(71,9) [sensor west] - cable(72,9) - cable(73,9) -
# connector(74,9) [output east] - ID reader(75,9); controller(71,8).
# A true sensor sets the bit of its output colour
# (`LogicChannelSettings.java:104-111`); the output reads the two channel
# colours it names and combines them through its LogicFilter
# (`RSOutput.java:25-28`, `LogicOperations.java:8-17,75-102`). The reader
# cable parses the emitted level back.
block_at 70 9 minecraft:redstone_block
block_at 71 9 xnet:connector
block_at 72 9 xnet:netcable
block_at 73 9 xnet:netcable
block_at 74 9 xnet:connector
block_at 75 9 "integrateddynamics:cable[part_west=reader]"
block_at 71 8 xnet:controller
ctl wait 8
state=$(ctl block 75 100 9 | jq -r '.state // .name // "unknown"')
echo "  reader cable at 75,100,9: $state"
case "$state" in integrateddynamics:cable*) ;; *) fail "the logic filter's reader cable did not register: $state" ;; esac
say "xnet channel 71 100 8 0 logic"
ctl wait 2 >/dev/null
say "xnet connector 71 100 8 0 71 100 9 west sensor"
ctl wait 2 >/dev/null
say "xnet operator 71 100 8 0 71 100 9 west gt"
ctl wait 2 >/dev/null
say "xnet threshold 71 100 8 0 71 100 9 west 5"
ctl wait 2 >/dev/null
say "xnet color 71 100 8 0 71 100 9 west red"
ctl wait 2 >/dev/null
say "xnet connector 71 100 8 0 74 100 9 east output"
ctl wait 2 >/dev/null
say "xnet redstoneout 71 100 8 0 74 100 9 east 7"
ctl wait 2 >/dev/null
say "xnet input 71 100 8 0 74 100 9 east 1 red"
ctl wait 2 >/dev/null
say "xnet input 71 100 8 0 74 100 9 east 2 blue"
ctl wait 2 >/dev/null
expect_info 71 100 8 "71,100,9 west sensor rs gt 5, colour red"
expect_info 71 100 8 "74,100,9 east output 7 direct red"
# Set the output's filter, let one paid window run, and read the sink.
ao_window() { # FILTER EXPECTED
    say "xnet logicfilter 71 100 8 0 74 100 9 east $1"
    ctl wait 2 >/dev/null
    charge_xnet 71 100 8 30
    drain_frozen 71 100 8
    AO_LEVEL=""
    for _ in $(seq 1 12); do
        AO_LEVEL=$(id_cable_value 75 100 9)
        [ "$AO_LEVEL" = "$2" ] && break
        ctl wait 10 >/dev/null
    done
    echo "  filter $1: sink parsed level $AO_LEVEL (expected $2; red sensor set, input1 red, input2 blue)"
}
ao_expect() { # FILTER EXPECTED
    ao_window "$1" "$2"
    [ "$AO_LEVEL" = "$2" ] \
        || fail "the $1 output drove parsed level $AO_LEVEL, expected $2 (red sensor set, input1 red, input2 blue)"
}
ao_expect direct 7
ao_expect or 7
ao_expect and 0
ao_expect nand 7
ao_expect xor 7
ao_expect xnor 0
ao_expect nor 0
# The second input channel is really read: with both bits set AND turns
# true and XOR false on the same fixture.
say "xnet input 71 100 8 0 74 100 9 east 2 red"
ctl wait 2 >/dev/null
ao_expect and 7
ao_expect xor 0
# The bit is per colour: an input on a colour no sensor set reads false.
say "xnet input 71 100 8 0 74 100 9 east 1 blue"
ctl wait 2 >/dev/null
ao_expect direct 0
# Restore the red first input; the INVERTED window is the selftest's target.
say "xnet input 71 100 8 0 74 100 9 east 1 red"
ctl wait 2 >/dev/null
AO_FILTER=inverted
if [ "$SELFTEST" = logicfilter ]; then
    # The inversion: run the same window with DIRECT, so the demanded 0 is
    # observed as the configured 7 and the assertion below fails.
    AO_FILTER=direct
fi
ao_window "$AO_FILTER" 0
if [ "$AO_LEVEL" != 0 ]; then
    if [ "$SELFTEST" = logicfilter ]; then
        fail "SELFTEST: the $AO_FILTER output drove parsed level $AO_LEVEL where the inverted assertion demanded 0 (red sensor bit set, configured redstoneOut 7), so the check is alive"
    fi
    fail "the $AO_FILTER output drove parsed level $AO_LEVEL, expected 0 while its input bit was set"
fi

else
    echo "  BLOCKED(parent-pin): logic legs R..AO skipped - the integrateddynamics cable did not register in this game (sibling package pins 11cd443, game at 7ec3f5b)"
fi
echo "== AP: the logic channel's stateful filters and the impulse modifier =="
# A fixture of its own (the AO one reads through integrateddynamics):
# redstone block(85,9) - connector(86,9) [sensor west, colour red] -
# cable(87,9) - cable(88,9) - connector(89,9) [output east, level 7] -
# dropper(90,9) into chest(90,10); controller(86,8). Toggling the block
# behind the sensor is one edge of the red bit (place = rising, remove =
# falling). A dropper fires once per rising edge of the power it sees, so the
# chest counts the one-tick pulses of COUNTER and TIMER
# (`LogicOperations.java:51-73`) and the on-flips of LATCH (`:41-49`) long
# after them; a redstone lamp carries the impulse's sustained answer
# (`:75-102`).
block_at 85 9 minecraft:redstone_block
block_at 86 9 xnet:connector
block_at 87 9 xnet:netcable
block_at 88 9 xnet:netcable
block_at 89 9 xnet:connector
block_at 86 8 xnet:controller
block_at 90 9 "minecraft:dropper[facing=south]"
block_at 90 10 minecraft:chest
ctl wait 8
ap_source() { # on|off
    if [ "$1" = on ]; then
        block_at 85 9 minecraft:redstone_block
    else
        block_at 85 9 minecraft:air
    fi
    ctl wait 6 >/dev/null
}
ap_chest() { # EXPECTED WHAT
    local held
    held=$(count 90 100 10 minecraft:stone)
    echo "  chest holds $held"
    [ "$held" = "$1" ] || fail "$2: the chest holds $held, expected $1"
}
ap_lit() {
    ctl block 90 100 9 | jq -r '.state // .name // "unknown"' | grep -o 'lit=[a-z]*' | head -1
}
ap_lamp() { # LIT WHAT
    local lit
    lit=$(ap_lit)
    echo "  lamp ${lit:-unlit}"
    [ "$lit" = "lit=$1" ] || fail "$2: the lamp shows ${lit:-no lit state}, expected lit=$1"
}
say "xnet channel 86 100 8 0 logic"
ctl wait 2 >/dev/null
say "xnet connector 86 100 8 0 86 100 9 west sensor"
ctl wait 2 >/dev/null
say "xnet operator 86 100 8 0 86 100 9 west gt"
ctl wait 2 >/dev/null
say "xnet threshold 86 100 8 0 86 100 9 west 5"
ctl wait 2 >/dev/null
say "xnet color 86 100 8 0 86 100 9 west red"
ctl wait 2 >/dev/null
say "xnet connector 86 100 8 0 89 100 9 east output"
ctl wait 2 >/dev/null
say "xnet redstoneout 86 100 8 0 89 100 9 east 7"
ctl wait 2 >/dev/null
say "xnet input 86 100 8 0 89 100 9 east 1 red"
ctl wait 2 >/dev/null
charge_xnet 86 100 8 5000
ap_source off

# LATCH (`LogicOperations.java:41-49`): the first rising edge flips it on,
# the falling edge holds it, the second rising edge flips it off, the third on
# again. The chest counts on-flips (one stone each): 1, 1, 1, 2. The second
# edge's count is the hold's proof: had the latch dropped with the input, that
# edge would have fired again.
say "xnet logicfilter 86 100 8 0 89 100 9 east latch"
ctl wait 4 >/dev/null
ctl container 90 100 9 minecraft:stone 64 >/dev/null
fresh_chest 90 10
ap_source on
ap_chest 1 "the latch's first rising edge flips it on"
ap_source off
ap_source on
if [ "$SELFTEST" = logicstate ]; then
    ap_chest 2 "SELFTEST: the latch dropped with its input, so the second rising edge fired again"
else
    ap_chest 1 "the latch held its 7 across the falling edge, so the second rising edge fired nothing"
fi
ap_source off
ap_source on
ap_chest 2 "the latch's third rising edge flips it on again"

# COUNTER (`LogicOperations.java:51-63`): holder 2 pulses on every second
# rising edge. A holder change restarts the count at the holder
# (`RSOutput.java:149-152`), so the first tick after it pulses once: settle,
# then start clean.
say "xnet logicfilter 86 100 8 0 89 100 9 east counter"
ctl wait 4 >/dev/null
say "xnet counter 86 100 8 0 89 100 9 east 2"
ctl wait 4 >/dev/null
expect_info 86 100 8 "89,100,9 east output 7 counter red, counter 2"
ctl wait 10 >/dev/null
fresh_chest 90 10
ap_source off
ap_source on
ap_chest 0 "after one rising edge of two"
ap_source off
ap_source on
ap_chest 1 "after two rising edges"
ap_source off
ap_source on
ap_chest 1 "after three rising edges"
ap_source off
ap_source on
ap_chest 2 "after four rising edges"

# TIMER (`LogicOperations.java:65-73`) ignores its input: it pulses on the
# holder's schedule, so the same window fires about twice as often at
# holder 5 as at holder 10.
say "xnet logicfilter 86 100 8 0 89 100 9 east timer"
ctl wait 4 >/dev/null
say "xnet timer 86 100 8 0 89 100 9 east 5"
ctl wait 4 >/dev/null
expect_info 86 100 8 "89,100,9 east output 7 timer red, timer 5"
ctl wait 10 >/dev/null
fresh_chest 90 10
ctl wait 120 >/dev/null
ap_fast=$(count 90 100 10 minecraft:stone)
say "xnet timer 86 100 8 0 89 100 9 east 10"
ctl wait 4 >/dev/null
ctl wait 10 >/dev/null
fresh_chest 90 10
ctl wait 120 >/dev/null
ap_slow=$(count 90 100 10 minecraft:stone)
echo "  120 ticks: holder 5 moved $ap_fast, holder 10 moved $ap_slow"
[ "$ap_fast" -ge 15 ] || fail "holder 5 fired only $ap_fast times in 120 ticks"
[ "$ap_fast" -le 25 ] || fail "holder 5 fired $ap_fast times in 120 ticks, more than one per six"
[ "$ap_slow" -ge 6 ] || fail "holder 10 fired only $ap_slow times in 120 ticks"
[ "$ap_slow" -le 15 ] || fail "holder 10 fired $ap_slow times in 120 ticks, more than one per eleven"
[ "$ap_fast" -gt "$ap_slow" ] || fail "the timer ignored its holder ($ap_fast vs $ap_slow)"

# IMPULSE (`LogicOperations.java:75-102`): after the input falls the output
# stays up for the remaining duration, where without it the same fall drops
# it at once. A lamp carries the level.
block_at 90 9 minecraft:redstone_lamp
say "xnet logicfilter 86 100 8 0 89 100 9 east direct"
ctl wait 4 >/dev/null
say "xnet impulse 86 100 8 0 89 100 9 east on"
ctl wait 4 >/dev/null
say "xnet impulseduration 86 100 8 0 89 100 9 east 60"
ctl wait 4 >/dev/null
expect_info 86 100 8 "89,100,9 east output 7 direct red, impulse 60"
ap_source off
ap_source on
ap_source off
ap_lamp true "the impulse holds the answer after the input falls"
AP_LIT=true
for _ in $(seq 1 40); do
    AP_LIT=$(ap_lit)
    [ "${AP_LIT:-lit=false}" = "lit=false" ] && break
    ctl wait 2 >/dev/null
done
[ "${AP_LIT:-lit=false}" = "lit=false" ] || fail "the impulse never ran out (lamp $AP_LIT)"
ap_source on
ap_lamp true "a new rising edge retriggers the impulse"
say "xnet impulse 86 100 8 0 89 100 9 east off"
ctl wait 4 >/dev/null
ap_source off
ap_source on
ap_source off
ctl wait 4 >/dev/null
ap_lamp false "without the impulse the fall drops the answer at once"

echo "== AQ: the redstone gate of an entry (checkRedstone, every channel kind) =="
# The shared gate (`DefaultChannelSettings.checkRedstone:33-43`, `RSMode`):
# IGNORED always opens; ON only while the connector receives redstone power;
# OFF only while it does not; PULSE once per rising edge of that power. The
# AP fixture is reused: the sensor's red bit follows the redstone block at
# 85,9 and the output at 89,9 drives 7 through the dropper into the chest.
# The output connector's own redstone input is a redstone block at 89,8
# (diagonal to the dropper, so it powers only the connector).
block_at 90 9 "minecraft:dropper[facing=south]"
block_at 89 8 minecraft:air
say "xnet logicfilter 86 100 8 0 89 100 9 east direct"
ctl wait 4 >/dev/null
say "xnet input 86 100 8 0 89 100 9 east 1 red"
ctl wait 4 >/dev/null
say "xnet redstoneout 86 100 8 0 89 100 9 east 7"
ctl wait 4 >/dev/null
say "xnet impulse 86 100 8 0 89 100 9 east off"
ctl wait 4 >/dev/null
ap_source off
say "xnet redstone 86 100 8 0 89 100 9 east on"
ctl wait 6 >/dev/null
expect_info 86 100 8 "89,100,9 east output 7 direct red, rs on"
say "xnet redstone 86 100 8 0 89 100 9 east warp"
ctl wait 4 >/dev/null
expect_info 86 100 8 "89,100,9 east output 7 direct red, rs on"
ctl container 90 100 9 minecraft:stone 64 >/dev/null
fresh_chest 90 10

# ON, connector unpowered: the gate is closed, so the sensor's true bit
# never reaches the output.
ap_source on
ctl wait 40 >/dev/null
if [ "$SELFTEST" = redstonegate ]; then
    ap_chest 1 "SELFTEST: the closed redstone gate still drove the output"
else
    ap_chest 0 "a closed redstone gate kept the output dark"
fi

# Powering the connector's own input opens the gate; the filter already
# answers true, so the held 7 is one rising edge into the dropper.
block_at 89 8 minecraft:redstone_block
ctl wait 10 >/dev/null
ap_chest 1 "an open redstone gate drove the configured 7"

# Still open: the next sensor edge is the next pulse.
ap_source off
ctl wait 6 >/dev/null
ap_source on
ctl wait 6 >/dev/null
ap_chest 2 "the open gate followed the filter's next edge"

# Unpowered again: closed, and the source edges drive nothing.
block_at 89 8 minecraft:air
ctl wait 10 >/dev/null
ap_source off
ctl wait 6 >/dev/null
ap_source on
ctl wait 6 >/dev/null
ap_chest 2 "a closed gate ignored the next edge"

# OFF is the inverse: open while unpowered, closed once powered.
ap_source off
ctl wait 6 >/dev/null
say "xnet redstone 86 100 8 0 89 100 9 east off"
ctl wait 6 >/dev/null
ap_source on
ctl wait 6 >/dev/null
ap_chest 3 "OFF let the edge through while unpowered"
block_at 89 8 minecraft:redstone_block
ctl wait 10 >/dev/null
ap_source off
ctl wait 6 >/dev/null
ap_source on
ctl wait 6 >/dev/null
ap_chest 3 "OFF blocked the edge once powered"

# PULSE: one open tick per rising edge of the connector's power. The switch
# to pulse consumes the count accumulated by the earlier placements (the
# jar compares prevPulse 0 with the counter too); the sensor is off then, so
# that pending pulse drives nothing.
ap_source off
ctl wait 6 >/dev/null
say "xnet redstone 86 100 8 0 89 100 9 east pulse"
ctl wait 6 >/dev/null
ap_source on
ctl wait 6 >/dev/null
ap_chest 3 "PULSE stayed closed without a new edge"
block_at 89 8 minecraft:air
ctl wait 8 >/dev/null
block_at 89 8 minecraft:redstone_block
ctl wait 10 >/dev/null
ap_chest 4 "PULSE opened once on the rising edge"
ctl wait 40 >/dev/null
ap_chest 4 "PULSE did not repeat while the power stayed on"
block_at 89 8 minecraft:air
ctl wait 8 >/dev/null
block_at 89 8 minecraft:redstone_block
ctl wait 10 >/dev/null
ap_chest 5 "PULSE opened on the next rising edge"

# IGNORED opens the gate whatever the power.
ap_source off
ctl wait 6 >/dev/null
say "xnet redstone 86 100 8 0 89 100 9 east ignored"
ctl wait 6 >/dev/null
ap_source on
ctl wait 6 >/dev/null
ap_chest 6 "IGNORED passed the edge while powered"
block_at 89 8 minecraft:air
ctl wait 10 >/dev/null
ap_source off
ctl wait 6 >/dev/null
ap_source on
ctl wait 6 >/dev/null
ap_chest 7 "IGNORED passed the edge unpowered"

echo "== AR: the item channel's extract-mode slot cursor (FIRST/RND/ORDER) =="
# `ItemConnectorSettings.getExtractMode` with the channel's saved
# `extractIndices` (`ItemChannelSettings.getStartExtractIndex:233-269`,
# `rememberExtractIndex:151-155`): FIRST always starts at slot 0, ORDER at
# the cursor the last operation left, RND at a random non-empty slot. The A
# fixture is reused; each `container` call fills the next empty slot, so two
# calls put 64 stone in slot 0 and 64 in slot 1, and a slot's count shows
# whether a cursor ever started there.
say "xnet speed 1 100 1 0 1 100 0 west 10"
say "xnet stack 1 100 1 0 1 100 0 west single"
say "xnet amount 1 100 1 0 1 100 0 west 1"
say "xnet count 1 100 1 0 1 100 0 west -"
say "xnet filter 1 100 1 0 1 100 0 west -"
say "xnet blacklist 1 100 1 0 1 100 0 west off"
say "xnet mode 1 100 1 0 priority"
say "xnet redstone 1 100 1 0 1 100 0 west ignored"
ctl wait 4 >/dev/null
read -r ar_held _ _ <<< "$(snap_energy 1 100 1)"
if [ "${ar_held:-0}" = 0 ]; then charge_xnet 1 100 1 100000; fi
ar_fill() {
    fresh_chest 0 0
    ctl wait 2 >/dev/null
    ctl container 0 100 0 minecraft:stone 64 >/dev/null
    ctl container 0 100 0 minecraft:stone 64 >/dev/null
    ctl wait 2 >/dev/null
}
ar_fill
ar_s0=$(slot_count 0 100 0 0)
ar_s1=$(slot_count 0 100 0 1)
echo "  source slots before FIRST: $ar_s0 / $ar_s1"
# The extractor keeps running between the fill and this read, so slot 0 may
# already have lost one operation's item; slot 1 cannot have (FIRST starts at 0).
{ [ "$ar_s0" -ge 55 ] && [ "$ar_s1" = 64 ]; } \
    || fail "the source chest did not fill two slots ($ar_s0/$ar_s1)"
say "xnet extractmode 1 100 1 0 1 100 0 west first"
ctl wait 3 >/dev/null
expect_chat "extract mode first"
ctl wait 100 >/dev/null
ar_f0=$(slot_count 0 100 0 0)
ar_f1=$(slot_count 0 100 0 1)
echo "  FIRST after 100 ticks: $ar_f0 / $ar_f1 (the second slot must be untouched)"
[ "$ar_f1" = 64 ] || fail "FIRST drained the second slot ($ar_f1 left of 64)"
[ $(( ar_s0 - ar_f0 )) -ge 3 ] || fail "FIRST did not drain the first slot ($ar_f0 of $ar_s0 left)"

say "xnet extractmode 1 100 1 0 1 100 0 west order"
ctl wait 3 >/dev/null
expect_info 1 100 1 "xm order"
# One settling operation consumes its slot and leaves the cursor on the next
# (the FIRST window left it at 1); the window then alternates 0/1.
ctl wait 20 >/dev/null
ar_o0=$(slot_count 0 100 0 0)
ar_o1=$(slot_count 0 100 0 1)
ctl wait 100 >/dev/null
ar_o0d=$(( ar_o0 - $(slot_count 0 100 0 0) ))
ar_o1d=$(( ar_o1 - $(slot_count 0 100 0 1) ))
echo "  ORDER window: slot 0 lost $ar_o0d, slot 1 lost $ar_o1d"
if [ "$SELFTEST" = extractmode ]; then
    [ "$ar_o1d" = 0 ] || fail "SELFTEST: ORDER drained the second slot by $ar_o1d items, so the check is alive"
else
    [ "$ar_o1d" -ge 3 ] || fail "ORDER did not drain the second slot ($ar_o1d items)"
    [ "$ar_o0d" -ge 3 ] || fail "ORDER did not drain the first slot ($ar_o0d items)"
fi

ar_fill
say "xnet extractmode 1 100 1 0 1 100 0 west rnd"
ctl wait 3 >/dev/null
expect_info 1 100 1 "xm rnd"
ar_target=$(count 5 100 0 minecraft:stone)
ctl wait 200 >/dev/null
ar_r0=$(slot_count 0 100 0 0)
ar_r1=$(slot_count 0 100 0 1)
ar_moved=$(( $(count 5 100 0 minecraft:stone) - ar_target ))
echo "  RND window: $ar_moved item(s) reached the destination, source slots $ar_r0 / $ar_r1"
[ "$ar_moved" -ge 15 ] || fail "RND moved only $ar_moved items in 200 ticks"
[ "$ar_r0" -lt 64 ] || fail "RND never started at slot 0 (slot 0 still 64)"
[ "$ar_r1" -lt 64 ] || fail "RND never started at slot 1 (slot 1 still 64)"

echo "== AS: the item filter's matching toggles (tags/meta/nbt) =="
# Upstream `ItemFilterCache.match` (`ItemConnectorSettings.getMatcher:223-248`):
# tag matching makes a stack match when it shares an item tag with a filter
# entry; metadata matching also compares its damage and NBT matching its
# components. The A fixture is reused; the destination is emptied between the
# windows and every number is parsed from a chest.
say "xnet speed 1 100 1 0 1 100 0 west 10"
say "xnet stack 1 100 1 0 1 100 0 west single"
say "xnet amount 1 100 1 0 1 100 0 west 1"
say "xnet count 1 100 1 0 1 100 0 west -"
say "xnet extractmode 1 100 1 0 1 100 0 west first"
say "xnet blacklist 1 100 1 0 1 100 0 west off"
say "xnet redstone 1 100 1 0 1 100 0 west ignored"
say "xnet filter 1 100 1 0 1 100 0 west -"
say "xnet filtermode 1 100 1 0 1 100 0 west tags off"
say "xnet filtermode 1 100 1 0 1 100 0 west meta off"
say "xnet filtermode 1 100 1 0 1 100 0 west nbt off"
ctl wait 4 >/dev/null
read -r as_held _ _ <<< "$(snap_energy 1 100 1)"
if [ "${as_held:-0}" = 0 ]; then charge_xnet 1 100 1 100000; fi
as_fill() {
    fresh_chest 0 0
    fresh_chest 5 0
    ctl wait 2 >/dev/null
    ctl container 0 100 0 minecraft:oak_planks 4 >/dev/null
    ctl container 0 100 0 minecraft:birch_planks 16 >/dev/null
    ctl container 0 100 0 minecraft:stone 16 >/dev/null
    ctl wait 2 >/dev/null
}
say "xnet filter 1 100 1 0 1 100 0 west minecraft:oak_planks"
ctl wait 3 >/dev/null
expect_info 1 100 1 "filter minecraft:oak_planks"
as_fill
ctl wait 100 >/dev/null
as_off_oak=$(count 5 100 0 minecraft:oak_planks)
as_off_birch=$(count 5 100 0 minecraft:birch_planks)
as_off_stone=$(count 5 100 0 minecraft:stone)
echo "  tags off: oak $as_off_oak, birch $as_off_birch, stone $as_off_stone"
[ "$as_off_birch" = 0 ] || fail "a plain id filter took $as_off_birch birch planks (only oak is listed)"
[ "$as_off_stone" = 0 ] || fail "a plain id filter took $as_off_stone stone"
[ "$as_off_oak" -ge 3 ] || fail "the id filter took only $as_off_oak oak planks"
# Tags matching on: birch shares #minecraft:planks with the oak entry, stone
# shares nothing.
fresh_chest 5 0
say "xnet filtermode 1 100 1 0 1 100 0 west tags on"
ctl wait 3 >/dev/null
expect_chat "tags matching is on"
expect_info 1 100 1 "filter minecraft:oak_planks, tags"
ctl wait 100 >/dev/null
as_on_oak=$(count 5 100 0 minecraft:oak_planks)
as_on_birch=$(count 5 100 0 minecraft:birch_planks)
as_on_stone=$(count 5 100 0 minecraft:stone)
echo "  tags on: oak $as_on_oak, birch $as_on_birch, stone $as_on_stone"
if [ "$SELFTEST" = filtermode ]; then
    [ "$as_on_birch" = 0 ] || fail "SELFTEST: the tags filter drained $as_on_birch birch planks, so the check is alive"
else
    [ "$as_on_birch" -ge 3 ] || fail "the tags filter took only $as_on_birch birch planks (same #minecraft:planks)"
fi
[ "$as_on_stone" = 0 ] || fail "the tags filter took $as_on_stone stone (not a plank)"
# Metadata and NBT matching: a damaged pickaxe differs from the filter's fresh
# stack in its damage (metadata) and in its components (NBT), so each toggle
# refuses it while the plain filter takes it; a fresh pickaxe passes all.
as_pickaxe() { # as_pickaxe DAMAGE
    # The channel keeps running while the fixture is written, so an operation
    # can move the pickaxe between the two container reads (source read 1,
    # then the move, destination read 1 = 2). The window is retried instead of
    # asserting a race: each attempt clears both chests and rewrites the item.
    as_here=0
    for as_attempt in 1 2 3 4 5; do
        fresh_chest 0 0
        fresh_chest 5 0
        ctl wait 2 >/dev/null
        if [ "$1" = 0 ]; then
            ctl container 0 100 0 minecraft:diamond_pickaxe 1 >/dev/null
        else
            ctl command "execute in minecraft:the_end run data merge block 0 100 0 {Items:[{Slot:0b,id:\"minecraft:diamond_pickaxe\",count:1,components:{\"minecraft:damage\":$1}}]}" >/dev/null
        fi
        ctl wait 2 >/dev/null
        as_here=$(( $(count 0 100 0 minecraft:diamond_pickaxe) + $(count 5 100 0 minecraft:diamond_pickaxe) ))
        [ "$as_here" = 1 ] && return 0
        echo "  fixture attempt $as_attempt raced the channel ($as_here pickaxes); retrying"
    done
    fail "the fixture did not hold the pickaxe (damage $1): $as_here"
}
say "xnet filtermode 1 100 1 0 1 100 0 west tags off"
say "xnet filter 1 100 1 0 1 100 0 west -"
say "xnet filter 1 100 1 0 1 100 0 west minecraft:diamond_pickaxe"
ctl wait 3 >/dev/null
as_pickaxe 5
ctl wait 60 >/dev/null
echo "  damaged pickaxe, meta off: destination $(count 5 100 0 minecraft:diamond_pickaxe)"
[ "$(count 5 100 0 minecraft:diamond_pickaxe)" -ge 1 ] || fail "a plain filter did not take a damaged pickaxe"
say "xnet filtermode 1 100 1 0 1 100 0 west meta on"
ctl wait 3 >/dev/null
expect_info 1 100 1 "filter minecraft:diamond_pickaxe, meta"
as_pickaxe 5
ctl wait 60 >/dev/null
echo "  damaged pickaxe, meta on: destination $(count 5 100 0 minecraft:diamond_pickaxe)"
[ "$(count 5 100 0 minecraft:diamond_pickaxe)" = 0 ] || fail "metadata matching took a pickaxe whose damage differs"
say "xnet filtermode 1 100 1 0 1 100 0 west meta off"
say "xnet filtermode 1 100 1 0 1 100 0 west nbt on"
ctl wait 3 >/dev/null
expect_info 1 100 1 "filter minecraft:diamond_pickaxe, nbt"
as_pickaxe 5
ctl wait 60 >/dev/null
echo "  damaged pickaxe, nbt on: destination $(count 5 100 0 minecraft:diamond_pickaxe)"
[ "$(count 5 100 0 minecraft:diamond_pickaxe)" = 0 ] || fail "NBT matching took a pickaxe whose components differ"
# The differential: an unmodified pickaxe passes the same NBT filter.
as_pickaxe 0
ctl wait 60 >/dev/null
echo "  fresh pickaxe, nbt on: destination $(count 5 100 0 minecraft:diamond_pickaxe)"
[ "$(count 5 100 0 minecraft:diamond_pickaxe)" -ge 1 ] || fail "NBT matching refused an unmodified pickaxe"
say "xnet filtermode 1 100 1 0 1 100 0 west nbt off"
# Leave the A fixture as D expects it (a cleared filter and the default
# toggles), with its source empty for D's own refill.
say "xnet filter 1 100 1 0 1 100 0 west -"
ctl wait 3 >/dev/null
fresh_chest 0 0
ctl wait 2 >/dev/null

echo "== AT: the item channel's indexed filter (filterIndex over the controller's slots) =="
# Upstream `ItemConnectorSettings.getIndexFilterMatcher` (`:251-258`) over
# `IControllerContext.getIndexedFilter`: an entry set to index N matches what
# the controller's slot N-1 holds, ORed with the entry's own filter when that
# list is not empty (and alone when it is). The controller's four slots
# (upstream `FILTER_SLOTS`, filled with filter module items) are set here with
# /xnet indexfilter. The A fixture is reused; every number is parsed from a
# chest.
say "xnet speed 1 100 1 0 1 100 0 west 10"
say "xnet stack 1 100 1 0 1 100 0 west single"
say "xnet amount 1 100 1 0 1 100 0 west 1"
say "xnet count 1 100 1 0 1 100 0 west -"
say "xnet extractmode 1 100 1 0 1 100 0 west first"
say "xnet blacklist 1 100 1 0 1 100 0 west off"
say "xnet redstone 1 100 1 0 1 100 0 west ignored"
say "xnet filtermode 1 100 1 0 1 100 0 west tags off"
say "xnet filtermode 1 100 1 0 1 100 0 west meta off"
say "xnet filtermode 1 100 1 0 1 100 0 west nbt off"
say "xnet filter 1 100 1 0 1 100 0 west -"
say "xnet filterindex 1 100 1 0 1 100 0 west -"
for at_i in 1 2 3 4; do say "xnet indexfilter 1 100 1 $at_i -"; done
ctl wait 4 >/dev/null
read -r at_held _ _ <<< "$(snap_energy 1 100 1)"
if [ "${at_held:-0}" = 0 ]; then charge_xnet 1 100 1 100000; fi
at_fill() {
    fresh_chest 0 0
    fresh_chest 5 0
    ctl wait 2 >/dev/null
    ctl container 0 100 0 minecraft:stone 16 >/dev/null
    ctl container 0 100 0 minecraft:dirt 16 >/dev/null
    ctl wait 2 >/dev/null
}
at_one() { # at_one ITEM
    fresh_chest 0 0
    fresh_chest 5 0
    ctl wait 2 >/dev/null
    ctl container 0 100 0 "$1" 16 >/dev/null
    ctl wait 2 >/dev/null
}
say "xnet indexfilter 1 100 1 1 minecraft:stone"
say "xnet indexfilter 1 100 1 2 minecraft:dirt"
ctl wait 3 >/dev/null
expect_info 1 100 1 "indexed filter 1: minecraft:stone"
expect_info 1 100 1 "indexed filter 2: minecraft:dirt"
say "xnet filterindex 1 100 1 0 1 100 0 west 1"
ctl wait 3 >/dev/null
expect_chat "filter index is 1"
expect_info 1 100 1 "filter all, idx 1"
at_fill
ctl wait 100 >/dev/null
at1_stone=$(count 5 100 0 minecraft:stone)
at1_dirt=$(count 5 100 0 minecraft:dirt)
echo "  index 1 (stone): destination stone $at1_stone, dirt $at1_dirt"
if [ "$SELFTEST" = filterindex ]; then
    [ "$at1_stone" = 0 ] || fail "SELFTEST: the indexed filter drained $at1_stone stone, so the check is alive"
else
    [ "$at1_stone" -ge 3 ] || fail "the indexed filter took only $at1_stone stone"
    [ "$at1_dirt" = 0 ] || fail "the indexed filter took $at1_dirt dirt (index 1 names stone)"
fi
# Index 2 names dirt: the other item drains and the stone count stays put.
say "xnet filterindex 1 100 1 0 1 100 0 west 2"
ctl wait 3 >/dev/null
expect_info 1 100 1 "filter all, idx 2"
# Baseline after the switch: an operation between the previous count and this
# command still ran under index 1 (a live channel), so the old count is not a
# valid baseline for "stone stopped".
at2_stone_base=$(count 5 100 0 minecraft:stone)
ctl wait 100 >/dev/null
at2_dirt=$(count 5 100 0 minecraft:dirt)
at2_stone=$(count 5 100 0 minecraft:stone)
echo "  index 2 (dirt): destination dirt $at2_dirt, stone $at2_stone (baseline $at2_stone_base)"
[ "$at2_dirt" -ge 3 ] || fail "the second indexed filter took only $at2_dirt dirt"
[ "$at2_stone" = "$at2_stone_base" ] || fail "index 2 moved stone ($at2_stone_base -> $at2_stone)"
# The entry's own filter is ORed with the index: with dirt listed and index 1
# (stone), each item still moves on its own window.
say "xnet filter 1 100 1 0 1 100 0 west minecraft:dirt"
say "xnet filterindex 1 100 1 0 1 100 0 west 1"
ctl wait 3 >/dev/null
expect_info 1 100 1 "filter minecraft:dirt, idx 1"
at_one minecraft:stone
ctl wait 100 >/dev/null
at3_stone=$(count 5 100 0 minecraft:stone)
echo "  own dirt filter + index 1 (stone in source): destination stone $at3_stone"
[ "$at3_stone" -ge 3 ] || fail "the index did not widen the entry filter (stone $at3_stone)"
at_one minecraft:dirt
ctl wait 100 >/dev/null
at3_dirt=$(count 5 100 0 minecraft:dirt)
echo "  own dirt filter + index 1 (dirt in source): destination dirt $at3_dirt"
[ "$at3_dirt" -ge 3 ] || fail "the entry filter stopped matching beside the index (dirt $at3_dirt)"
# An index whose controller slot is empty matches nothing: slot 4 is empty.
say "xnet filter 1 100 1 0 1 100 0 west -"
say "xnet filterindex 1 100 1 0 1 100 0 west 4"
ctl wait 3 >/dev/null
at_fill
ctl wait 100 >/dev/null
at4_stone=$(count 5 100 0 minecraft:stone)
at4_dirt=$(count 5 100 0 minecraft:dirt)
echo "  index 4 (empty slot): destination stone $at4_stone, dirt $at4_dirt"
[ "$at4_stone" = 0 ] && [ "$at4_dirt" = 0 ] || fail "an empty indexed slot matched (stone $at4_stone, dirt $at4_dirt)"
# Leave the A fixture as D expects it: no index, no indexed entries, no
# filter, its source empty for D's own refill.
say "xnet filterindex 1 100 1 0 1 100 0 west -"
for at_i in 1 2 3 4; do say "xnet indexfilter 1 100 1 $at_i -"; done
ctl wait 3 >/dev/null
fresh_chest 0 0
ctl wait 2 >/dev/null

echo "== AU: the connector colour mask (context.matchColor, the other half of checkRedstone) =="
# Upstream gates every entry on `context.matchColor(settings.getColorsMask())`
# (`DefaultChannelSettings.checkRedstone`, rftoolsbase): an entry's four
# "enable on color" slots (`AbstractConnectorSettings.calculateColorsMask`) must
# all be present in the controller's mask, which is the OR of the enabled
# channels' getColors() (`TileEntityController.java:295-307`) - and only the
# logic channel answers any (its true sensors' output colours,
# `LogicChannelSettings.java:104-111`). The A fixture is reused: its extractor
# at 1,0 feeds the source; the insert connector at 4,0 gets a second, north
# inserter (destination chest at 4,-1), and logic channel 1 reads the chest at
# 1,-1 through a sensor on the same connector. Every count is parsed from a
# destination chest.
block_at 4 -1 minecraft:chest
block_at 1 -1 minecraft:chest
fresh_chest 4 -1
fresh_chest 1 -1
ctl wait 2 >/dev/null
ctl container 1 100 -1 minecraft:stone 10 >/dev/null
say "xnet channel 1 100 1 1 logic"
say "xnet connector 1 100 1 1 1 100 0 north sensor"
say "xnet sensormode 1 100 1 1 1 100 0 north item"
say "xnet operator 1 100 1 1 1 100 0 north gt"
say "xnet threshold 1 100 1 1 1 100 0 north 5"
say "xnet color 1 100 1 1 1 100 0 north red"
say "xnet connector 1 100 1 0 4 100 0 north ins"
say "xnet enablecolor 1 100 1 0 4 100 0 east 0 red"
say "xnet enablecolor 1 100 1 0 4 100 0 north 0 blue"
ctl wait 4 >/dev/null
expect_info 1 100 1 "4,100,0 east insert"
expect_info 1 100 1 "4,100,0 north insert"
expect_info 1 100 1 "4,100,0 east insert, 1 item every 10 ticks, priority 0, filter all, single, enable on red"
expect_info 1 100 1 "4,100,0 north insert, 1 item every 10 ticks, priority 0, filter all, single, enable on blue"
expect_info 1 100 1 "1,100,0 north sensor item gt 5"
say "xnet charge 1 100 1 100000"
ctl wait 2 >/dev/null
au_held=$(snap_energy 1 100 1 | cut -d' ' -f1)
echo "  controller buffer topped up to $au_held FE"
[ "${au_held:-0}" -ge 50000 ] || fail "the controller buffer is only $au_held FE"
refill 0 100 0 20
ctl wait 60 >/dev/null
expect_info 1 100 1 "color mask red"
au_east1=$(count 5 100 0 minecraft:stone)
au_north1=$(count 4 100 -1 minecraft:stone)
echo "  mask red: east destination stone $au_east1, north destination stone $au_north1"
if [ "$SELFTEST" = colourmask ]; then
    [ "$au_east1" = 0 ] || fail "SELFTEST: the red-masked inserter moved $au_east1 stone with the controller mask red, so the check is alive"
else
    [ "$au_east1" -ge 3 ] || fail "the red-masked inserter moved only $au_east1 stone"
    [ "$au_north1" = 0 ] || fail "the blue-masked inserter moved $au_north1 stone while the mask was red"
fi
# Switch the sensor's colour: the controller mask becomes blue, the other
# inserter takes over and the first destination keeps its count.
say "xnet color 1 100 1 1 1 100 0 north blue"
ctl wait 40 >/dev/null
expect_info 1 100 1 "color mask blue"
# Baseline after the switch (the old-mask operation in flight has landed by
# now): the red-masked inserter must not move after it.
au_east_base=$(count 5 100 0 minecraft:stone)
ctl wait 100 >/dev/null
au_east2=$(count 5 100 0 minecraft:stone)
au_north2=$(count 4 100 -1 minecraft:stone)
echo "  mask blue: east destination stone $au_east2, north destination stone $au_north2"
[ "$au_north2" -ge 3 ] || fail "the blue-masked inserter moved only $au_north2 stone after the switch"
[ "$au_east2" = "$au_east_base" ] || fail "the red-masked inserter kept moving after the switch ($au_east_base -> $au_east2)"
# A sensor that reads false clears the mask: every masked inserter is gated.
fresh_chest 1 -1
ctl wait 40 >/dev/null
expect_info 1 100 1 "color mask none"
au_east3=$(count 5 100 0 minecraft:stone)
au_north3=$(count 4 100 -1 minecraft:stone)
ctl wait 60 >/dev/null
au_east4=$(count 5 100 0 minecraft:stone)
au_north4=$(count 4 100 -1 minecraft:stone)
echo "  mask none: east $au_east3 -> $au_east4, north $au_north3 -> $au_north4"
[ "$au_east4" = "$au_east3" ] && [ "$au_north4" = "$au_north3" ] \
    || fail "an entry moved with the controller mask empty"
# Restore the A fixture for D: the extra inserter, the logic channel and both
# masks go.
say "xnet enablecolor 1 100 1 0 4 100 0 east 0 off"
say "xnet enablecolor 1 100 1 0 4 100 0 north 0 off"
say "xnet remove 1 100 1 0 4 100 0 north"
say "xnet channel 1 100 1 1 none"
ctl wait 4 >/dev/null
fresh_chest 0 0
ctl wait 2 >/dev/null

echo "== AV: the connector's enabled sides (ConnectorData, six bits) =="
# Upstream saves six enabled bits per connector (`ConnectorData.EMPTY = 0x3f`,
# all on) and gates `isConnectable` on them (`ConnectorBlock.java:237-252`):
# the visual arm and the controller screen's list of connected blocks
# (`TileEntityController.getConnectedBlockPositions:462-478`). A channel entry
# that already exists keeps ticking: the channel resolves the neighbour's
# capability itself (`ItemChannelSettings.getItemHandlerAt:541-544`) and never
# re-reads the mask. This phase proves each half; /xnet side is the GUI's
# direction toggle (`ConnectorTileEntity.CMD_ENABLE`).
connector_side() { # X Z FACE -> true|false from /xnet info's sides line
    say "xnet info $1 100 $2"
    ctl wait 3 >/dev/null
    # `ctl messages` lists the newest chat line first.
    ctl messages 40 | jq -r '.chat[]' | grep "at $1,100,$2: sides" | head -1 | grep -o "$3=[a-z]*" | cut -d= -f2
}
connector_arm() { # X Z FACE -> the block state arm
    ctl block "$1" 100 "$2" | jq -r '.state' | grep -o "$3=[a-z]*" | cut -d= -f2
}
[ "$(connector_side 1 0 west)" = true ] || fail "a fresh connector's west side did not read enabled"
say "xnet side 1 100 0 west off"
ctl wait 3 >/dev/null
av_mask=$(connector_side 1 0 west)
av_arm=$(connector_arm 1 0 west)
echo "  west off: info says $av_mask, the arm is $av_arm"
[ "$av_mask" = false ] || fail "/xnet side off left the west side enabled ($av_mask)"
[ "$av_arm" = false ] || fail "the west arm did not follow the mask ($av_arm)"
# An existing entry is not re-gated by the mask: the jar's tick never reads it.
av_before=$(count 5 100 0 minecraft:stone)
refill 0 100 0 4
ctl wait 100 >/dev/null
av_moved=$(( $(count 5 100 0 minecraft:stone) - av_before ))
echo "  with west disabled the existing entry still moved $av_moved"
[ "$av_moved" -ge 2 ] || fail "an existing entry stopped when its connector side was disabled ($av_moved moved); the jar does not re-gate it"
# Creating an entry on the disabled side is refused: upstream's screen lists
# only connectable sides. The extractor is removed first so the create is the test.
say "xnet remove 1 100 1 0 1 100 0 west"
ctl wait 2 >/dev/null
say "xnet connector 1 100 1 0 1 100 0 west ext"
ctl wait 3 >/dev/null
av_refused=0
ctl messages 12 | jq -r '.chat[]' | grep -q "is not enabled" && av_refused=1
echo "  creating an entry on the disabled side: refused=$av_refused"
if [ "$SELFTEST" = connectorside ]; then
    [ "$av_refused" = 0 ] || fail "SELFTEST: the disabled connector side refused the entry, so the check is alive"
else
    [ "$av_refused" = 1 ] || fail "the disabled connector side accepted a new entry"
fi
# Re-enabling accepts the same create and the channel moves again.
say "xnet side 1 100 0 west on"
ctl wait 3 >/dev/null
av_mask=$(connector_side 1 0 west)
echo "  west on again: info says $av_mask"
[ "$av_mask" = true ] || fail "/xnet side on did not re-enable the west side ($av_mask)"
say "xnet connector 1 100 1 0 1 100 0 west ext"
ctl wait 3 >/dev/null
expect_info 1 100 1 "1,100,0 west extract"
av_before=$(count 5 100 0 minecraft:stone)
refill 0 100 0 4
ctl wait 100 >/dev/null
av_moved2=$(( $(count 5 100 0 minecraft:stone) - av_before ))
echo "  100 ticks after re-enabling moved $av_moved2"
[ "$av_moved2" -ge 2 ] || fail "the re-enabled side moved only $av_moved2"
# Leave west off: D proves the mask is saved on the connector's block entity.
say "xnet side 1 100 0 west off"
ctl wait 3 >/dev/null
fresh_chest 0 0
ctl wait 2 >/dev/null

echo "== AW: a channel's own enabled toggle (ChannelInfo.enabled) =="
# Upstream saves one boolean per channel (`ChannelInfo.java:52,63,113`, the
# codec's `enabled` field) and `TileEntityController.tickServer:290-300` skips
# a disabled channel before it pays the 1 FE tick cost and ticks it: the
# channel keeps its connector entries, and `findChannelInfo` still lists it.
# The A fixture is reused; west is re-enabled first (AV left it off for D) so
# the connector mask is not a second variable in this window.
say "xnet side 1 100 0 west on"
ctl wait 3 >/dev/null
# The A controller's buffer was topped up in AU, so it can still pay; no
# recharge is needed (and a drain would take thousands of ticks at 1+2 FE).
refill 0 100 0 10
say "xnet channel 1 100 1 0 enabled off"
ctl wait 10 >/dev/null
# The channel is still listed with its connectors; the flag is the readout's
# new suffix and the "channel(s) enabled" count drops to 0.
expect_info 1 100 1 "channel 0 item, 2 connector(s), priority, disabled"
expect_info 1 100 1 "0 channel(s) enabled"
# The baseline comes after the disable: measured before it, one operation can
# slip between the source and destination counts while the channel is still
# on (measured 2026-12-20: source 10 -> 9, destination +0, operations and
# buffer unchanged).
aw_src0=$(count 0 100 0 minecraft:stone)
aw_dst0=$(count 5 100 0 minecraft:stone)
read -r aw_held0 aw_ops0 aw_tick0 <<< "$(snap_energy 1 100 1)"
ctl wait 100 >/dev/null
read -r aw_held1 aw_ops1 aw_tick1 <<< "$(snap_energy 1 100 1)"
aw_moved_off=$(( $(count 5 100 0 minecraft:stone) - aw_dst0 ))
aw_src1=$(count 0 100 0 minecraft:stone)
echo "  disabled over 100 ticks: destination +$aw_moved_off, source $aw_src0 -> $aw_src1, operations $aw_ops0 -> $aw_ops1, buffer $aw_held0 -> $aw_held1 FE"
if [ "$SELFTEST" = channelenabled ]; then
    [ "$aw_moved_off" -gt 0 ] || fail "SELFTEST: the disabled channel moved $aw_moved_off stone, so the check is alive"
else
    [ "$aw_moved_off" = 0 ] || fail "the disabled channel moved $aw_moved_off stone"
    [ "$aw_src1" = "$aw_src0" ] || fail "the disabled channel drained the source ($aw_src0 -> $aw_src1)"
    [ "$aw_ops1" = "$aw_ops0" ] || fail "the disabled channel paid operations ($aw_ops0 -> $aw_ops1)"
    [ "$aw_held1" = "$aw_held0" ] || fail "the disabled channel paid its tick cost (buffer $aw_held0 -> $aw_held1 FE)"
fi
say "xnet channel 1 100 1 0 enabled on"
ctl wait 3 >/dev/null
expect_info 1 100 1 "1 channel(s) enabled"
ctl wait 100 >/dev/null
aw_moved_on=$(( $(count 5 100 0 minecraft:stone) - aw_dst0 ))
echo "  enabled again over 100 ticks: destination +$aw_moved_on in total"
[ "$aw_moved_on" -ge 3 ] || fail "the re-enabled channel moved only $aw_moved_on stone"
# Leave west off: D proves the connector mask is saved on its block entity.
say "xnet side 1 100 0 west off"
ctl wait 3 >/dev/null
fresh_chest 0 0
ctl wait 2 >/dev/null

echo "== AX: a channel's own name (ChannelInfo.channelName) =="
# Upstream saves a free-text name per channel (`ChannelInfo.java:51` the
# codec's optional `name` field, default "", `getChannelName:105-107`,
# `setChannelName:109-111`); the controller screen edits it
# (`GuiController.java:361`, written back at `TileEntityController.java:568-569`)
# and routers pair remote channels by it (`TileEntityRouter.java:162-191`).
# The screen's text field is gap 3 here, so `/xnet channel <pos> <channel>
# name <text>` is the port's stand-in; `-` clears it.
say "xnet channel 1 100 1 0 name Intake"
ctl wait 3 >/dev/null
expect_info 1 100 1 "channel 0 item, 2 connector(s), priority, named Intake"
# The summary line of the channel (its kind word, not a connector entry line,
# which starts with a position): the readback the name check is about.
ax_summary() { # X Y Z CHANNEL -> the newest /xnet info summary line of that channel
    ctl messages 12 | jq -r '.chat[]' \
        | grep -E "at $1,$2,$3: channel $4 (item|energy|fluid|logic)[, ]" | head -1
}
ax_named=$(ax_summary 1 100 1 0)
echo "  name read back: $ax_named"
case "$ax_named" in
    *"named Intake"*) ;;
    *) fail "the channel summary did not read back the name: '$ax_named'" ;;
esac
if [ "$SELFTEST" = channelname ]; then
    fail "SELFTEST: the channel at 1,100,1 reads back '$ax_named' after /xnet channel name, so the check is alive"
fi
say "xnet channel 1 100 1 0 name -"
ctl wait 3 >/dev/null
expect_info 1 100 1 "channel 0 item, 2 connector(s), priority"
ax_cleared=$(ax_summary 1 100 1 0)
echo "  after name -: $ax_cleared"
case "$ax_cleared" in
    *named*) fail "clearing the channel name left '$ax_cleared'" ;;
esac
# A name keeps its spaces (the text argument is greedy), and a second channel
# stays unnamed: the differential that the name is per channel.
say "xnet channel 1 100 1 0 name Main Intake"
say "xnet channel 1 100 1 1 item"
ctl wait 3 >/dev/null
expect_info 1 100 1 "named Main Intake"
say "xnet info 1 100 1"
ctl wait 3 >/dev/null
ax_second=$(ax_summary 1 100 1 1)
echo "  channel 1: $ax_second"
case "$ax_second" in
    *named*) fail "an unnamed channel reads back '$ax_second'" ;;
esac
say "xnet channel 1 100 1 1 none"
say "xnet channel 1 100 1 0 name Intake"
ctl wait 3 >/dev/null
fresh_chest 0 0
ctl wait 2 >/dev/null

echo "== AY: the controller's error state (a second provider on its blob) =="
# Upstream `TileEntityController.tickServer:276-286`: while
# `worldBlob.getNetworksAt(pos).size() > 1` the controller sets its block's
# ERROR property and returns before power and channels; otherwise it clears
# it and ticks. That set is the network providers on the position's blob
# (`ChunkBlob.fixNetworkAllocations`), and every controller is one provider of
# its own network id (`findNeighbourConnector` -> `createNetworkProvider`,
# `:1082-1112`), so a second controller wired into the same run is the error.
# A second connector of another network is NOT: a different colour is a
# different blob, and same-colour runs merge through the controller's own
# segment into one blob with one provider.
# Dedicated lane z=-5: chest(0) - connector(1) - cable(2) - cable(3) -
# connector(4) - chest(5), controller(1,101,-5) above the west connector and
# the second controller(4,101,-5) above the east one.
block_at 0 -5 minecraft:chest
block_at 1 -5 xnet:connector
block_at 2 -5 xnet:netcable
block_at 3 -5 xnet:netcable
block_at 4 -5 xnet:connector
block_at 5 -5 minecraft:chest
ctl command "execute in minecraft:the_end run setblock 1 101 -5 xnet:controller" >/dev/null
ctl wait 8
refill 0 100 -5 20
charge_xnet 1 101 -5 100000
say "xnet channel 1 101 -5 0 item"
ctl wait 2 >/dev/null
say "xnet connector 1 101 -5 0 1 100 -5 west ext"
ctl wait 2 >/dev/null
say "xnet connector 1 101 -5 0 4 100 -5 east ins"
ctl wait 3 >/dev/null
expect_info 1 101 -5 "channel 0 item, 2 connector(s)"
ay_state() { # X Y Z: a controller's block state
    ctl block "$1" "$2" "$3" | jq -r '.state // .name // "unknown"'
}
ay_single=$(ay_state 1 101 -5)
echo "  one controller: $ay_single"
case "$ay_single" in
    *"error=false"*) ;;
    *) fail "the controller without a second provider reads '$ay_single', expected error=false" ;;
esac
before=$(count 5 100 -5 minecraft:stone)
ctl wait 60 >/dev/null
after=$(count 5 100 -5 minecraft:stone)
echo "  it moves: $(( after - before )) stone in 60 ticks"
[ "$(( after - before ))" -ge 3 ] \
    || fail "the single controller moved $(( after - before )) stone in 60 ticks, expected about 6"
ctl command "execute in minecraft:the_end run tp @s 1.5 100 -7.5" >/dev/null
ctl wait 5
ctl look-at block 1 101 -5 >/dev/null
ctl wait 5
ctl screenshot "${SHOT_DIR:-$(dirname "$SOCK")}/xnet-controller-error-false.png" >/dev/null
echo "  screenshot: ${SHOT_DIR:-$(dirname "$SOCK")}/xnet-controller-error-false.png"
# The second controller above the east connector: same blob, second provider.
ctl command "execute in minecraft:the_end run setblock 4 101 -5 xnet:controller" >/dev/null
ctl wait 10
ay_first=$(ay_state 1 101 -5)
ay_second=$(ay_state 4 101 -5)
echo "  two controllers: $ay_first ; $ay_second"
case "$ay_first" in
    *"error=true"*) ;;
    *) fail "the controller sharing its blob reads '$ay_first', expected error=true" ;;
esac
case "$ay_second" in
    *"error=true"*) ;;
    *) fail "the second controller reads '$ay_second', expected error=true" ;;
esac
ctl screenshot "${SHOT_DIR:-$(dirname "$SOCK")}/xnet-controller-error-true.png" >/dev/null
echo "  screenshot: ${SHOT_DIR:-$(dirname "$SOCK")}/xnet-controller-error-true.png"
before=$(count 5 100 -5 minecraft:stone)
source_before=$(count 0 100 -5 minecraft:stone)
ctl wait 100 >/dev/null
after=$(count 5 100 -5 minecraft:stone)
moved=$(( after - before ))
echo "  errored over 100 ticks: destination +$moved, source $source_before -> $(count 0 100 -5 minecraft:stone)"
if [ "$SELFTEST" = controllererror ]; then
    [ "$moved" -gt 0 ] \
        || fail "SELFTEST: the errored controller moved $moved stone in 100 ticks (the inversion demands movement), so the check is alive"
else
    [ "$moved" = 0 ] || fail "the errored controller moved $moved stone in 100 ticks"
    [ "$(count 0 100 -5 minecraft:stone)" = "$source_before" ] || fail "the errored controller drained its source"
fi
# Removing the second provider restores the tick and the state.
ctl command "execute in minecraft:the_end run setblock 4 101 -5 minecraft:air" >/dev/null
ctl wait 10
ay_restored=$(ay_state 1 101 -5)
echo "  removed: $ay_restored"
case "$ay_restored" in
    *"error=false"*) ;;
    *) fail "the controller reads '$ay_restored' after the second provider was removed, expected error=false" ;;
esac
before=$(count 5 100 -5 minecraft:stone)
for _ in $(seq 1 60); do
    [ "$(count 5 100 -5 minecraft:stone)" -gt "$before" ] && break
    ctl wait 10 >/dev/null
done
echo "  it moves again: $(( $(count 5 100 -5 minecraft:stone) - before )) stone"
[ "$(count 5 100 -5 minecraft:stone)" -gt "$before" ] \
    || fail "the controller did not resume after the second provider was removed"

echo "== AZ: the controller's facing state (the placer's direction) =="
# Upstream `BaseBlock.getStateForPlacement` (McJtyLib, RotationType.ROTATION,
# the controller's type): FACING = OrientationTools.getFacingFromEntity(pos,
# placer), the opposite of the placer's horizontal `Entity.getDirection()`;
# the jar's blockstate rotates the model for every face
# (assets/xnet/blockstates/controller.json maps facing=north to the unrotated
# model and x/y rotations for the other five).
# The pocket at x=2..9, z=11..15 is clear of every other phase (a static walk
# of this file's placements): a floor is laid there and `ctl place` aims the
# player at the floor's top face before clicking, so the yaw is the geometry
# from the player to the cell. South of the first cell reads facing=south;
# east of the second reads facing=east.
ctl command "execute in minecraft:the_end run fill 2 99 11 9 99 15 minecraft:stone" >/dev/null
ctl command "execute in minecraft:the_end run fill 2 100 11 9 104 15 minecraft:air" >/dev/null
ctl command "clear @s" >/dev/null
ctl give xnet:controller 2 >/dev/null || fail "give xnet:controller failed"
ctl wait 3
ctl select 1 >/dev/null || true
ctl wait 2
# `ctl place` aims and clicks in one command, but the click reads the player
# entity's rotation, which the aim reaches only on the next tick: pre-aim at
# the same face point and let a tick pass, so the click uses this yaw.
ctl command "execute in minecraft:the_end run tp @s 4.5 100 15.5" >/dev/null
ctl wait 3
ctl look-at 4.5 100 12.5 >/dev/null
ctl wait 2
ctl place 4 100 12 --item xnet:controller >/dev/null || fail "cannot place the controller from the south"
ctl wait 3
az_south=$(ay_state 4 100 12)
echo "  placed from the south: $az_south"
ctl command "execute in minecraft:the_end run tp @s 9.5 100 14.5" >/dev/null
ctl wait 3
ctl look-at 6.5 100 14.5 >/dev/null
ctl wait 2
ctl place 6 100 14 --item xnet:controller >/dev/null || fail "cannot place the controller from the east"
ctl wait 3
az_east=$(ay_state 6 100 14)
echo "  placed from the east: $az_east"
if [ "$SELFTEST" = controllerfacing ]; then
    case "$az_south" in
    *"facing=south"*)
        fail "SELFTEST: the controller placed from the south reads '$az_south', so the check is alive"
        ;;
    esac
else
    case "$az_south" in
    *"facing=south"*) ;;
    *) fail "the controller placed from the south reads '$az_south', expected facing=south" ;;
    esac
    case "$az_east" in
    *"facing=east"*) ;;
    *) fail "the controller placed from the east reads '$az_east', expected facing=east" ;;
    esac
fi
# The visual differential: the same two blocks from the south (the first one's
# front toward the camera) and from the east (the second one's front).
ctl command "execute in minecraft:the_end run tp @s 4.5 100 15.5" >/dev/null
ctl look-at 4 100.5 12 >/dev/null
ctl wait 5
ctl screenshot "${SHOT_DIR:-$(dirname "$SOCK")}/xnet-controller-facing-south.png" >/dev/null
echo "  screenshot: ${SHOT_DIR:-$(dirname "$SOCK")}/xnet-controller-facing-south.png"
ctl command "execute in minecraft:the_end run tp @s 9.5 100 14.5" >/dev/null
ctl look-at 6 100.5 14 >/dev/null
ctl wait 5
ctl screenshot "${SHOT_DIR:-$(dirname "$SOCK")}/xnet-controller-facing-east.png" >/dev/null
echo "  screenshot: ${SHOT_DIR:-$(dirname "$SOCK")}/xnet-controller-facing-east.png"

echo "== V: the advanced connector runs at the 5-tick floor (normal floors at 10) =="
# advanced net: chest(50,2) - advanced connector(51,2) - cable(52,2) -
# cable(53,2) - connector(54,2) - chest(55,2); controller(51,3) on the
# advanced connector. Normal net mirrors it at x=57..62, controller(58,3).
# Both single mode, both seeded 64 stone; the advanced extractor is set to
# the advanced list head (5 ticks), the normal extractor asks for 5 too and
# is clamped to its list head (10) — the differential, parsed in the info
# readout before any window runs.
block_at 50 2 minecraft:chest
block_at 51 2 xnet:advanced_connector
block_at 52 2 xnet:netcable
block_at 53 2 xnet:netcable
block_at 54 2 xnet:connector
block_at 55 2 minecraft:chest
block_at 51 3 xnet:controller
block_at 57 2 minecraft:chest
block_at 58 2 xnet:connector
block_at 59 2 xnet:netcable
block_at 60 2 xnet:netcable
block_at 61 2 xnet:connector
block_at 62 2 minecraft:chest
block_at 58 3 xnet:controller
ctl wait 8
state=$(ctl block 51 100 2 | jq -r '.state // .name // "unknown"')
echo "  advanced connector at 51,100,2: $state"
case "$state" in xnet:advanced_connector*) ;; *) fail "the advanced connector did not register: $state" ;; esac
refill 50 100 2 64
refill 57 100 2 64
# Both entries are added while the controllers' buffers are 0 (frozen).
say "xnet channel 51 100 3 0 item"
ctl wait 2 >/dev/null
say "xnet connector 51 100 3 0 51 100 2 west ext"
ctl wait 2 >/dev/null
say "xnet speed 51 100 3 0 51 100 2 west 5"
ctl wait 2 >/dev/null
say "xnet connector 51 100 3 0 54 100 2 east ins"
ctl wait 2 >/dev/null
say "xnet channel 58 100 3 0 item"
ctl wait 2 >/dev/null
say "xnet connector 58 100 3 0 58 100 2 west ext"
ctl wait 2 >/dev/null
say "xnet speed 58 100 3 0 58 100 2 west 5"
ctl wait 2 >/dev/null
say "xnet connector 58 100 3 0 61 100 2 east ins"
ctl wait 3 >/dev/null
expect_info 51 100 3 "51,100,2 west extract, 1 item every 5 ticks"
expect_info 58 100 3 "58,100,2 west extract, 1 item every 10 ticks"
# A 140 FE frozen window is exactly 100 paid ticks at the advanced floor:
# 100 x 1 FE channel cost + 20 due operations x 2 FE = 140, moving exactly
# 20 stone. The normal net's 120 FE window is the same 100 ticks at its
# 10-tick floor: 100 + 10 x 2, moving exactly 10.
read -r c_held0 c_ops0 c_tick0 <<< "$(snap_energy 51 100 3)"
[ "$c_held0" = 0 ] || fail "the advanced controller was not at 0 FE before the window ($c_held0)"
charge_xnet 51 100 3 140
drain_frozen 51 100 3
read -r c_held1 c_ops1 c_tick1 <<< "$(snap_energy 51 100 3)"
adv_ops=$(( c_ops1 - c_ops0 ))
adv_moved=$(count 55 100 2 minecraft:stone)
echo "  advanced window: $adv_moved stone moved in $adv_ops paid operation(s) at 5 ticks each (buffer $c_held1 FE)"
if [ "$SELFTEST" = advanced ]; then
    fail "SELFTEST: the advanced extractor moved $adv_moved stone in $adv_ops paid operations at the 5-tick floor, so the check is alive"
fi
[ "$adv_ops" = 20 ] || fail "the 140 FE window paid $adv_ops advanced operations, expected exactly 20"
[ "$adv_moved" = 20 ] || fail "the advanced extractor moved $adv_moved stone in the 100-tick window, expected exactly 20"
[ "$(count 50 100 2 minecraft:stone)" = 44 ] || fail "the advanced source did not lose exactly 20 stone ($(count 50 100 2 minecraft:stone) left)"
read -r c_held0 c_ops0 c_tick0 <<< "$(snap_energy 58 100 3)"
[ "$c_held0" = 0 ] || fail "the normal controller was not at 0 FE before the window ($c_held0)"
charge_xnet 58 100 3 120
drain_frozen 58 100 3
read -r c_held1 c_ops1 c_tick1 <<< "$(snap_energy 58 100 3)"
norm_ops=$(( c_ops1 - c_ops0 ))
norm_moved=$(count 62 100 2 minecraft:stone)
echo "  normal window (differential): $norm_moved stone moved in $norm_ops paid operation(s) at the 10-tick floor (buffer $c_held1 FE)"
[ "$norm_ops" = 10 ] || fail "the 120 FE window paid $norm_ops normal operations, expected exactly 10"
[ "$norm_moved" = 10 ] || fail "the normal extractor moved $norm_moved stone in the 100-tick window, expected exactly 10"

echo "== V2: the advanced connector's own FE buffer holds exactly its capacity =="
# Charge past capacity through its ENERGY capability: exactly 500000 FE
# goes in (`Config.maxRfAdvancedConnector`), the readout parses it back,
# and one more FE is refused (stored stays 500000).
say "xnet charge 51 100 2 600000"
ctl wait 5 >/dev/null
expect_chat "charged 51,100,2 with 500000 FE (500000 FE stored)"
say "xnet info 51 100 2"
ctl wait 3 >/dev/null
lines=$(ctl messages 12 | jq -r '.chat[]' | grep "at 51,100,2:" | head -8)
echo "$lines" | sed 's/^/  /'
echo "$lines" | grep -q "energy 500000/500000 FE" || fail "the advanced connector buffer did not parse at exactly 500000/500000 FE"
say "xnet charge 51 100 2 1"
ctl wait 3 >/dev/null
expect_chat "charged 51,100,2 with 0 FE (500000 FE stored)"
echo "  advanced buffer: 500000/500000 FE parsed, overcharge refused"

echo "== AG: the advanced connector's rate ceilings (energy 100000, fluid 5000) =="
# Advanced energy lane: herculean storage(0,7) - advanced connector(1,7) -
# cable(2,7) - cable(3,7) - advanced connector(4,7) - herculean storage(5,7);
# controller(1,8) on the first connector. Both ends are advanced so the
# operation is not capped by the far side's rate. The entry defaults are the
# advanced ceilings (`EnergyChannelSettings.getRateOrMax` reads
# `Config.maxRfRateAdvanced` on an advanced connector); replacing the
# extractor's block with a normal connector is the differential: the same
# request clamps to the normal ceiling and the same window moves a tenth.
block_at 0 7 fluxnetworks:herculean_flux_storage
block_at 1 7 xnet:advanced_connector
block_at 2 7 xnet:netcable
block_at 3 7 xnet:netcable
block_at 4 7 xnet:advanced_connector
block_at 5 7 fluxnetworks:herculean_flux_storage
block_at 1 8 xnet:controller
ctl wait 8
state=$(ctl block 0 100 7 | jq -r '.state // .name // "unknown"')
echo "  energy source block at 0,100,7: $state"
FLUX_OK=0
case "$state" in fluxnetworks:herculean_flux_storage*) FLUX_OK=1 ;; esac
if [ "$FLUX_OK" = 1 ]; then
say "fluxnetworks network 30 0 100 7"
ctl wait 2 >/dev/null
say "fluxnetworks network 40 5 100 7"
ctl wait 2 >/dev/null
say "fluxnetworks energy 6000000 0 100 7"
ctl wait 3 >/dev/null
say "fluxnetworks energy 0 5 100 7"
ctl wait 2 >/dev/null
read -r src0 src_t0 <<< "$(snap_flux 0 100 7)"
read -r sink0 sink_t0 <<< "$(snap_flux 5 100 7)"
echo "  energy source known FE: $src0 (parsed), sink $sink0"
[ "$src0" = 6000000 ] || fail "the energy source did not hold the known 6000000 FE ($src0)"
say "xnet channel 1 100 8 0 energy"
ctl wait 2 >/dev/null
say "xnet connector 1 100 8 0 1 100 7 west ext"
ctl wait 2 >/dev/null
say "xnet connector 1 100 8 0 4 100 7 east ins"
ctl wait 2 >/dev/null
expect_info 1 100 8 "1,100,7 west extract, 100000 FE/tick, priority 0"
expect_info 1 100 8 "4,100,7 east insert, 100000 FE/tick, priority 0"
read -r c_held0 c_ops0 c_tick0 <<< "$(snap_energy 1 100 8)"
[ "$c_held0" = 0 ] || fail "the advancedrate controller was not at 0 FE before the window ($c_held0)"
# 150 FE is exactly 50 paid ticks (one channel + one operation each).
charge_xnet 1 100 8 150
drain_frozen 1 100 8
read -r c_held1 c_ops1 c_tick1 <<< "$(snap_energy 1 100 8)"
read -r src1 src_t1 <<< "$(snap_flux 0 100 7)"
read -r sink1 sink_t1 <<< "$(snap_flux 5 100 7)"
adv_ops=$(( c_ops1 - c_ops0 ))
adv_src=$(( src0 - src1 ))
adv_sink=$(( sink1 - sink0 ))
adv_expected=$(( 100000 * adv_ops ))
echo "  advanced window: $adv_ops paid energy tick(s) at 100000 FE/tick: source lost $adv_src FE, sink gained $adv_sink FE, expected $adv_expected; buffer $c_held1"
if [ "$SELFTEST" = advancedrate ]; then
    fail "SELFTEST: the advanced energy connector moved $adv_sink FE into the sink (source lost $adv_src FE) in $adv_ops paid ticks at 100000 FE/tick, so the check is alive"
fi
[ "$adv_ops" = 50 ] || fail "the 150 FE window paid $adv_ops advanced energy ticks, expected exactly 50"
[ "$adv_src" = "$adv_expected" ] || fail "the advanced source lost $adv_src FE in $adv_ops ticks at 100000 FE/tick, expected $adv_expected"
[ "$adv_sink" = "$adv_expected" ] || fail "the advanced sink gained $adv_sink FE in $adv_ops ticks at 100000 FE/tick, expected $adv_expected"
[ "$adv_src" = "$adv_sink" ] || fail "advanced transport was not conserved: source lost $adv_src FE, sink gained $adv_sink FE"
[ "$c_held1" = 0 ] || fail "the advancedrate controller buffer did not end the window at 0 FE ($c_held1)"
# The differential on the same lane: a normal connector clamps the request.
block_at 1 7 xnet:connector
ctl wait 4
say "xnet rate 1 100 8 0 1 100 7 west 100000"
ctl wait 2 >/dev/null
expect_info 1 100 8 "1,100,7 west extract, 10000 FE/tick, priority 0"
read -r src0 src_t0 <<< "$(snap_flux 0 100 7)"
read -r sink0 sink_t0 <<< "$(snap_flux 5 100 7)"
read -r c_held0 c_ops0 c_tick0 <<< "$(snap_energy 1 100 8)"
[ "$c_held0" = 0 ] || fail "the normal differential controller was not at 0 FE ($c_held0)"
charge_xnet 1 100 8 150
drain_frozen 1 100 8
read -r c_held1 c_ops1 c_tick1 <<< "$(snap_energy 1 100 8)"
read -r sink1 sink_t1 <<< "$(snap_flux 5 100 7)"
norm_ops=$(( c_ops1 - c_ops0 ))
norm_moved=$(( sink1 - sink0 ))
echo "  normal window (differential): $norm_ops paid energy tick(s) at 10000 FE/tick: sink gained $norm_moved FE"
[ "$norm_ops" = 50 ] || fail "the normal 150 FE window paid $norm_ops energy ticks, expected exactly 50"
[ "$norm_moved" = 500000 ] || fail "the normal connector moved $norm_moved FE in $norm_ops ticks, expected exactly 500000"
else
echo "  BLOCKED(parent-pin): advancedrate energy leg skipped — the herculean flux storage did not register in this game"
fi

echo "== AH: the advanced fluid connector takes 5000 mB (normal clamps to 1000) =="
# rancher(0,3) - advanced connector(1,3) - cable(2,3) - cable(3,3) -
# advanced connector(4,3) - rancher(5,3); controller(1,4).
block_at 0 3 industrialforegoing:animal_rancher
block_at 1 3 xnet:advanced_connector
block_at 2 3 xnet:netcable
block_at 3 3 xnet:netcable
block_at 4 3 xnet:advanced_connector
block_at 5 3 industrialforegoing:animal_rancher
block_at 1 4 xnet:controller
ctl wait 8
state=$(ctl block 0 100 3 | jq -r '.state // .name // "unknown"')
echo "  fluid source block at 0,100,3: $state"
IF_OK=0
case "$state" in industrialforegoing:animal_rancher*) IF_OK=1 ;; esac
if [ "$IF_OK" = 1 ]; then
say "industrialforegoing milk 0 100 3 8000"
ctl wait 3 >/dev/null
read -r src0 srcf0 src_t0 <<< "$(snap_rancher 0 100 3)"
read -r sink0 sinkf0 sink_t0 <<< "$(snap_rancher 5 100 3)"
echo "  fluid source known mB: $src0 (parsed, $srcf0), sink $sink0"
[ "$src0" = 8000 ] || fail "the fluid source did not hold the known 8000 mB ($src0)"
say "xnet channel 1 100 4 0 fluid"
ctl wait 2 >/dev/null
say "xnet connector 1 100 4 0 4 100 3 east ins"
ctl wait 2 >/dev/null
say "xnet connector 1 100 4 0 1 100 3 west ext"
ctl wait 3 >/dev/null
# The jar's fluid default has no advanced branch
# (`FluidConnectorSettings.getRate`): 1,000 on both connectors, then the
# advanced cap is an explicit rate the clamp admits.
expect_info 1 100 4 "1,100,3 west extract, 1000 mB per operation every 20 ticks, priority 0"
expect_info 1 100 4 "4,100,3 east insert, 1000 mB per operation every 20 ticks, priority 0"
say "xnet rate 1 100 4 0 1 100 3 west 5000"
ctl wait 2 >/dev/null
say "xnet rate 1 100 4 0 4 100 3 east 5000"
ctl wait 2 >/dev/null
expect_info 1 100 4 "1,100,3 west extract, 5000 mB per operation every 20 ticks, priority 0"
expect_info 1 100 4 "4,100,3 east insert, 5000 mB per operation every 20 ticks, priority 0"
read -r c_held0 c_ops0 c_tick0 <<< "$(snap_energy 1 100 4)"
[ "$c_held0" = 0 ] || fail "the fluid advancedrate controller was not at 0 FE ($c_held0)"
# 22 FE = 20 channel ticks + one due operation (one every 20 ticks).
charge_xnet 1 100 4 22
drain_frozen 1 100 4
read -r c_held1 c_ops1 c_tick1 <<< "$(snap_energy 1 100 4)"
read -r src1 srcf1 src_t1 <<< "$(snap_rancher 0 100 3)"
read -r sink1 sinkf1 sink_t1 <<< "$(snap_rancher 5 100 3)"
fluid_ops=$(( c_ops1 - c_ops0 ))
fluid_moved=$(( sink1 - sink0 ))
echo "  advanced fluid window: $fluid_ops paid operation(s) at 5000 mB: source lost $(( src0 - src1 )) mB, sink gained $fluid_moved mB"
[ "$fluid_ops" = 1 ] || fail "the 22 FE window paid $fluid_ops advanced fluid operations, expected exactly 1"
[ "$fluid_moved" = 5000 ] || fail "the advanced fluid connector moved $fluid_moved mB in one operation, expected exactly 5000"
[ "$sinkf1" = "industrialforegoing:milk" ] || fail "the advanced fluid sink did not hold the transported milk ($sinkf1)"
# The differential on the same lane: a normal connector clamps the request.
block_at 1 3 xnet:connector
ctl wait 4
say "xnet rate 1 100 4 0 1 100 3 west 5000"
ctl wait 2 >/dev/null
expect_info 1 100 4 "1,100,3 west extract, 1000 mB per operation every 20 ticks, priority 0"
read -r sink0 sinkf0 sink_t0 <<< "$(snap_rancher 5 100 3)"
read -r c_held0 c_ops0 c_tick0 <<< "$(snap_energy 1 100 4)"
[ "$c_held0" = 0 ] || fail "the normal fluid differential controller was not at 0 FE ($c_held0)"
charge_xnet 1 100 4 22
drain_frozen 1 100 4
read -r c_held1 c_ops1 c_tick1 <<< "$(snap_energy 1 100 4)"
read -r sink1 sinkf1 sink_t1 <<< "$(snap_rancher 5 100 3)"
norm_fluid_ops=$(( c_ops1 - c_ops0 ))
norm_fluid=$(( sink1 - sink0 ))
echo "  normal fluid window (differential): $norm_fluid_ops paid operation(s) at 1000 mB: sink gained $norm_fluid mB"
[ "$norm_fluid_ops" = 1 ] || fail "the normal 22 FE window paid $norm_fluid_ops fluid operations, expected exactly 1"
[ "$norm_fluid" = 1000 ] || fail "the normal fluid connector moved $norm_fluid mB in one operation, expected exactly 1000"
else
echo "  BLOCKED(parent-pin): advancedrate fluid leg skipped — the industrialforegoing rancher did not register in this game"
fi

echo "== AI: the advanced connector's access side =="
# `getAccessSide` (`ItemChannelSettings.java:548-554`): an advanced connector
# reaches `settings.getFacing()` - with no GUI facing override, the entry's own
# side - while a normal connector reaches `side.getOpposite()`. The fixture is
# a furnace, the pin's side-sensitive vanilla container
# (`AbstractFurnaceBlockEntity.getSlotsForFace`): its top face reaches only the
# input slot (0), its bottom face the output (2) and fuel (1) slots. The
# extractor connector sits at 20,100,7 with the furnace above it, so the
# entry's `up` side is the advanced access side and the normal one is `down`.
# The controller stands south of the extractor connector (20,100,8), off the
# cable run 20-21-22-23, so its network is the whole run.
block_at 20 7 xnet:advanced_connector
ctl command "execute in minecraft:the_end run setblock 20 101 7 minecraft:furnace" >/dev/null
block_at 20 8 xnet:controller
block_at 21 7 xnet:netcable
block_at 22 7 xnet:netcable
block_at 23 7 xnet:connector
block_at 24 7 minecraft:chest
ctl wait 8
state=$(ctl block 20 100 7 | jq -r '.state // .name // "unknown"')
echo "  extractor connector at 20,100,7: $state"
case "$state" in xnet:advanced_connector*) ;; *) fail "the advanced extractor connector did not register: $state" ;; esac
state=$(ctl block 20 101 7 | jq -r '.state // .name // "unknown"')
echo "  side-sensitive fixture at 20,101,7: $state"
case "$state" in minecraft:furnace*) ;; *) fail "the furnace fixture did not register: $state" ;; esac
# Two faces, two item ids: the input slot (top face) 16 emerald, the output
# slot (bottom face) 32 diamond. `/item replace` is not used because a
# furnace's canPlaceItem refuses both; the block entity's own saved items are
# written instead.
ctl command 'execute in minecraft:the_end run data merge block 20 101 7 {Items:[{Slot:0b,id:"minecraft:emerald",count:16},{Slot:2b,id:"minecraft:diamond",count:32}]}' >/dev/null
ctl wait 3
in0=$(count 20 101 7 minecraft:emerald)
out0=$(count 20 101 7 minecraft:diamond)
echo "  furnace seeded: input $in0 emerald, output $out0 diamond"
[ "$in0" = 16 ] || fail "the furnace input was not seeded with 16 emerald ($in0)"
[ "$out0" = 32 ] || fail "the furnace output was not seeded with 32 diamond ($out0)"
say "xnet channel 20 100 8 0 item"
ctl wait 2 >/dev/null
say "xnet connector 20 100 8 0 20 100 7 up ext"
ctl wait 2 >/dev/null
say "xnet connector 20 100 8 0 23 100 7 east ins"
ctl wait 3 >/dev/null
expect_info 20 100 8 "20,100,7 up extract, 1 item every 10 ticks"
read -r c_held0 c_ops0 c_tick0 <<< "$(snap_energy 20 100 8)"
[ "$c_held0" = 0 ] || fail "the accessside controller was not at 0 FE before the advanced window ($c_held0)"
charge_xnet 20 100 8 120
drain_frozen 20 100 8
read -r c_held1 c_ops1 c_tick1 <<< "$(snap_energy 20 100 8)"
ai_ops=$(( c_ops1 - c_ops0 ))
ai_allowed=$(count 24 100 7 minecraft:emerald)
ai_refused=$(count 24 100 7 minecraft:diamond)
echo "  advanced window: $ai_ops paid operation(s): destination got $ai_allowed emerald (entry side), $ai_refused diamond (refused side); furnace input $(count 20 101 7 minecraft:emerald), output $(count 20 101 7 minecraft:diamond)"
if [ "$SELFTEST" = accessside ]; then
    fail "SELFTEST: the advanced extractor moved $ai_allowed emerald(s) from its entry side and $ai_refused diamond(s) from the refused opposite face in $ai_ops paid operation(s), so the check is alive"
fi
[ "$ai_ops" = 10 ] || fail "the 120 FE window paid $ai_ops advanced operations, expected exactly 10"
[ "$ai_allowed" = 10 ] || fail "the advanced extractor moved $ai_allowed emerald from its entry side, expected exactly 10"
[ "$ai_refused" = 0 ] || fail "the advanced extractor moved $ai_refused diamond from the refused opposite face, expected exactly 0"
[ "$(count 20 101 7 minecraft:diamond)" = 32 ] || fail "the advanced extractor touched the furnace output (the refused face): $(count 20 101 7 minecraft:diamond) diamond left"
# The differential: the same entry on a normal connector reaches the
# opposite face, so the same window moves the output item instead.
fresh_chest 24 7
block_at 20 7 xnet:connector
ctl wait 4
read -r c_held0 c_ops0 c_tick0 <<< "$(snap_energy 20 100 8)"
[ "$c_held0" = 0 ] || fail "the normal differential controller was not at 0 FE ($c_held0)"
charge_xnet 20 100 8 120
drain_frozen 20 100 8
read -r c_held1 c_ops1 c_tick1 <<< "$(snap_energy 20 100 8)"
ai_norm_ops=$(( c_ops1 - c_ops0 ))
ai_norm_moved=$(count 24 100 7 minecraft:diamond)
ai_norm_other=$(count 24 100 7 minecraft:emerald)
echo "  normal window (differential): $ai_norm_ops paid operation(s): destination got $ai_norm_moved diamond, $ai_norm_other emerald; furnace input $(count 20 101 7 minecraft:emerald), output $(count 20 101 7 minecraft:diamond)"
[ "$ai_norm_ops" = 10 ] || fail "the 120 FE normal window paid $ai_norm_ops operations, expected exactly 10"
[ "$ai_norm_moved" = 10 ] || fail "the normal extractor moved $ai_norm_moved diamond from the opposite face, expected exactly 10"
[ "$ai_norm_other" = 0 ] || fail "the normal extractor moved $ai_norm_other emerald from the entry side, expected exactly 0"
[ "$(count 20 101 7 minecraft:emerald)" = 6 ] || fail "the furnace input changed across the normal window ($(count 20 101 7 minecraft:emerald) emerald left, expected 6)"

echo "== AJ: the advanced inserter's access side =="
# The destination call site of `getAccessSide` (`ItemChannelSettings.java:349`,
# `getItemHandlerAt(consumer.getConnectedEntity(), getAccessSide(consumer))`):
# AI proved the extractor arm (`:226`); this proves the inserter. The same
# side-sensitive furnace fixture: its top face reaches only the input slot (0),
# its bottom face the output (2) and fuel (1) slots. The advanced inserter sits
# below the furnace with its entry side `up`, so its access side is the top face
# while a normal connector's is the bottom face.
ctl command "execute in minecraft:the_end run fill 29 100 13 35 102 15 minecraft:air" >/dev/null
block_at 30 14 xnet:advanced_connector
ctl command "execute in minecraft:the_end run setblock 30 101 14 minecraft:furnace" >/dev/null
block_at 30 15 xnet:controller
block_at 31 14 xnet:netcable
block_at 32 14 xnet:netcable
block_at 33 14 xnet:connector
block_at 34 14 minecraft:chest
ctl wait 8
state=$(ctl block 30 100 14 | jq -r '.state // .name // "unknown"')
echo "  inserter connector at 30,100,14: $state"
case "$state" in xnet:advanced_connector*) ;; *) fail "the advanced inserter connector did not register: $state" ;; esac
state=$(ctl block 30 101 14 | jq -r '.state // .name // "unknown"')
echo "  side-sensitive fixture at 30,101,14: $state"
case "$state" in minecraft:furnace*) ;; *) fail "the furnace fixture did not register: $state" ;; esac
# The input slot stays empty (an occupied slot of another item refuses the
# insert); the fuel and output slots are seeded so the refused bottom face
# would show if it were reached.
ctl command 'execute in minecraft:the_end run data merge block 30 101 14 {Items:[{Slot:1b,id:"minecraft:coal",count:3},{Slot:2b,id:"minecraft:gold_ingot",count:7}]}' >/dev/null
fresh_chest 34 14
ctl container 34 100 14 minecraft:emerald 16 >/dev/null
ctl wait 3
echo "  furnace seeded: input empty, fuel $(count 30 101 14 minecraft:coal) coal, output $(count 30 101 14 minecraft:gold_ingot) gold; source chest $(count 34 100 14 minecraft:emerald) emerald"
echo "  furnace slots after seeding: $(ctl container 30 101 14 | jq -c '.slots')"
say "xnet channel 30 100 15 0 item"
ctl wait 2 >/dev/null
say "xnet connector 30 100 15 0 33 100 14 east ext"
ctl wait 2 >/dev/null
say "xnet connector 30 100 15 0 30 100 14 up ins"
ctl wait 3 >/dev/null
expect_info 30 100 15 "33,100,14 east extract, 1 item every 10 ticks"
expect_info 30 100 15 "30,100,14 up insert, 1 item every 10 ticks"
echo "  furnace slots before the advanced window: $(ctl container 30 101 14 | jq -c '.slots')"
read -r c_held0 c_ops0 c_tick0 <<< "$(snap_energy 30 100 15)"
[ "$c_held0" = 0 ] || fail "the inserter accessside controller was not at 0 FE before the advanced window ($c_held0)"
charge_xnet 30 100 15 120
drain_frozen 30 100 15
read -r c_held1 c_ops1 c_tick1 <<< "$(snap_energy 30 100 15)"
aj_ops=$(( c_ops1 - c_ops0 ))
# Item-based reads, not slot-indexed ones: emerald is accepted only by the
# furnace's top face (input slot 0) - the bottom face's fuel slot takes fuel
# and the output slot refuses everything - so 10 emerald anywhere in the
# furnace proves the top face was reached, and the seeded coal/gold staying
# proves the bottom face was not.
aj_furnace=$(count 30 101 14 minecraft:emerald)
aj_fuel=$(count 30 101 14 minecraft:coal)
aj_out=$(count 30 101 14 minecraft:gold_ingot)
aj_left=$(count 34 100 14 minecraft:emerald)
echo "  furnace slots after the advanced window: $(ctl container 30 101 14 | jq -c '.slots')"
echo "  fixture after the advanced window: $(ctl block 30 101 14 | jq -r '.state // .name // "unknown"')"
echo "  advanced window: $aj_ops paid operation(s): furnace got $aj_furnace emerald (entry side), fuel $aj_fuel coal, output $aj_out gold (refused side), source left $aj_left"
if [ "$SELFTEST" = accessside-insert ]; then
    fail "SELFTEST: the advanced inserter delivered $aj_furnace emerald(s) to the entry-side input and left $aj_fuel coal + $aj_out gold in the refused opposite-face slots in $aj_ops paid operation(s), so the check is alive"
fi
[ "$aj_ops" = 10 ] || fail "the 120 FE window paid $aj_ops advanced inserter operations, expected exactly 10"
[ "$aj_furnace" = 10 ] || fail "the advanced inserter delivered $aj_furnace emerald to the entry-side input, expected exactly 10"
[ "$aj_fuel" = 3 ] || fail "the refused fuel slot changed ($aj_fuel coal left, expected 3)"
[ "$aj_out" = 7 ] || fail "the refused output slot changed ($aj_out gold left, expected 7)"
[ "$aj_left" = 6 ] || fail "the source chest holds $aj_left emerald after the window, expected 6"
# The differential: the same entry on a normal connector reaches the opposite
# face, whose slots refuse emerald, so the item never leaves the source and the
# furnace keeps what the advanced window delivered.
fresh_chest 34 14
ctl container 34 100 14 minecraft:emerald 16 >/dev/null
block_at 30 14 xnet:connector
ctl wait 4
aj_norm_before=$(count 30 101 14 minecraft:emerald)
read -r c_held0 c_ops0 c_tick0 <<< "$(snap_energy 30 100 15)"
[ "$c_held0" = 0 ] || fail "the normal inserter differential controller was not at 0 FE ($c_held0)"
charge_xnet 30 100 15 120
drain_frozen 30 100 15
read -r c_held1 c_ops1 c_tick1 <<< "$(snap_energy 30 100 15)"
aj_norm_ops=$(( c_ops1 - c_ops0 ))
aj_norm_furnace=$(count 30 101 14 minecraft:emerald)
aj_norm_left=$(count 34 100 14 minecraft:emerald)
echo "  normal window (differential): $aj_norm_ops paid operation(s): furnace emerald $aj_norm_before -> $aj_norm_furnace, source left $aj_norm_left emerald"
[ "$aj_norm_ops" = 10 ] || fail "the 120 FE normal inserter window paid $aj_norm_ops operations, expected exactly 10"
[ "$aj_norm_furnace" = "$aj_norm_before" ] || fail "the normal inserter reached the entry side (furnace emerald $aj_norm_before -> $aj_norm_furnace), expected exactly 0 more"
[ "$aj_norm_left" = 16 ] || fail "the normal inserter moved items ($aj_norm_left emerald left in the source, expected 16)"

echo "== W: red and blue networks touch without joining (colours) =="
# red net: chest(50,4) - connector_red(51,4) - netcable_red(52,4) -
# netcable_red(53,4) - connector_red(54,4) - chest(55,4); controller
# above the west connector at (51,101,4) — (51,100,3) is the V
# advanced controller, so the red controller must not sit there.
# blue net directly south, its cables adjacent to the red ones:
# chest(50,5) - connector(51,5) - netcable(52,5) - netcable(53,5) -
# connector(54,5) - chest(55,5); controller(51,6). Upstream's blob rule
# (`ChunkBlob.java:260`) joins only equal colours, so the touching runs
# stay two networks owned by two controllers.
block_at 50 4 minecraft:chest
block_at 51 4 xnet:connector_red
block_at 52 4 xnet:netcable_red
block_at 53 4 xnet:netcable_red
block_at 54 4 xnet:connector_red
block_at 55 4 minecraft:chest
ctl command "execute in minecraft:the_end run setblock 51 101 4 xnet:controller" >/dev/null
block_at 50 5 minecraft:chest
block_at 51 5 xnet:connector
block_at 52 5 xnet:netcable
block_at 53 5 xnet:netcable
block_at 54 5 xnet:connector
block_at 55 5 minecraft:chest
block_at 51 6 xnet:controller
ctl wait 8
for spec in "51 4 xnet:connector_red" "54 4 xnet:connector_red" "52 4 xnet:netcable_red" "51 5 xnet:connector" "52 5 xnet:netcable"; do
    set -- $spec
    state=$(ctl block "$1" 100 "$2" | jq -r '.state // .name // "unknown"')
    case "$state" in "$3"*) ;; *) fail "the block at $1,100,$2 did not register as $3: $state" ;; esac
done
say "xnet info 51 101 4"; ctl wait 3 >/dev/null
rlines=$(ctl messages 12 | jq -r '.chat[]' | grep "at 51,101,4:" | head -8)
echo "$rlines" | sed 's/^/  /'
echo "$rlines" | grep -q "colour red" || fail "the red controller did not inherit the red colour: $rlines"
echo "$rlines" | grep -q "52,100,5" && fail "the red controller's network includes the touching blue cable: $rlines"
say "xnet info 51 100 6"; ctl wait 3 >/dev/null
blines=$(ctl messages 12 | jq -r '.chat[]' | grep "at 51,100,6:" | head -8)
echo "$blines" | sed 's/^/  /'
echo "$blines" | grep -q "colour blue" || fail "the blue controller did not inherit the blue colour: $blines"
echo "$blines" | grep -q "52,100,4" && fail "the blue controller's network includes the touching red cable: $blines"
refill 50 100 4 64
refill 50 100 5 64
say "xnet channel 51 101 4 0 item"
ctl wait 2 >/dev/null
say "xnet connector 51 101 4 0 51 100 4 west ext"
ctl wait 2 >/dev/null
say "xnet connector 51 101 4 0 54 100 4 east ins"
ctl wait 2 >/dev/null
say "xnet channel 51 100 6 0 item"
ctl wait 2 >/dev/null
say "xnet connector 51 100 6 0 51 100 5 west ext"
ctl wait 2 >/dev/null
say "xnet connector 51 100 6 0 54 100 5 east ins"
ctl wait 3 >/dev/null
expect_info 51 101 4 "51,100,4 west extract, 1 item every 10 ticks"
expect_info 51 100 6 "51,100,5 west extract, 1 item every 10 ticks"
# Frozen windows like V: 120 FE = 100 paid ticks x 1 + 10 ops x 2 at the
# default 10-tick rate. Red moves exactly 10 into its own sink and none
# into the touching blue sink; then blue moves exactly 10 into its own.
charge_xnet 51 101 4 120
drain_frozen 51 101 4
red_moved=$(count 55 100 4 minecraft:stone)
blue_count=$(count 55 100 5 minecraft:stone)
echo "  red window: red sink $red_moved stone, blue sink $blue_count stone (touching networks)"
if [ "$SELFTEST" = colours ]; then
    fail "SELFTEST: the red channel moved $red_moved stone into its own sink while the blue sink held $blue_count stone in the same window, so the check is alive"
fi
[ "$red_moved" = 10 ] || fail "the red extractor moved $red_moved stone in the 100-tick window, expected exactly 10"
[ "$blue_count" = 0 ] || fail "the blue sink gained $blue_count stone from the red channel (networks joined across colours)"
[ "$(count 50 100 4 minecraft:stone)" = 54 ] || fail "the red source did not lose exactly 10 stone"
[ "$(count 50 100 5 minecraft:stone)" = 64 ] || fail "the blue source lost stone to the red channel ($(count 50 100 5 minecraft:stone) left)"
charge_xnet 51 100 6 120
drain_frozen 51 100 6
blue_moved=$(count 55 100 5 minecraft:stone)
echo "  blue window: blue sink $blue_moved stone, red sink still $(count 55 100 4 minecraft:stone) stone"
[ "$blue_moved" = 10 ] || fail "the blue extractor moved $blue_moved stone in the 100-tick window, expected exactly 10"
[ "$(count 55 100 4 minecraft:stone)" = 10 ] || fail "the red sink changed during the blue window ($(count 55 100 4 minecraft:stone))"
[ "$(count 50 100 5 minecraft:stone)" = 54 ] || fail "the blue source did not lose exactly 10 stone"

echo "== X: yellow touches blue, green touches red, routing stands alone (colours2) =="
# Yellow z=10 x50-55 against blue z=11 x50-55; green z=10 x57-62 against
# red z=11 x57-62; routing z=12 x50-55 against the blue row. Controllers
# sit above their west connectors (y=101), touching only that connector.
# Frozen windows like W: 120 FE = 100 paid ticks + 10 ops at the default
# 10-tick rate; exactly 10 move in the yellow, then the green, sink.
block_at 50 10 minecraft:chest
block_at 51 10 xnet:connector_yellow
block_at 52 10 xnet:netcable_yellow
block_at 53 10 xnet:netcable_yellow
block_at 54 10 xnet:connector_yellow
block_at 55 10 minecraft:chest
ctl command "execute in minecraft:the_end run setblock 51 101 10 xnet:controller" >/dev/null
block_at 50 11 minecraft:chest
block_at 51 11 xnet:connector
block_at 52 11 xnet:netcable
block_at 53 11 xnet:netcable
block_at 54 11 xnet:connector
block_at 55 11 minecraft:chest
ctl command "execute in minecraft:the_end run setblock 51 101 11 xnet:controller" >/dev/null
block_at 57 10 minecraft:chest
block_at 58 10 xnet:connector_green
block_at 59 10 xnet:netcable_green
block_at 60 10 xnet:netcable_green
block_at 61 10 xnet:connector_green
block_at 62 10 minecraft:chest
ctl command "execute in minecraft:the_end run setblock 58 101 10 xnet:controller" >/dev/null
block_at 57 11 minecraft:chest
block_at 58 11 xnet:connector_red
block_at 59 11 xnet:netcable_red
block_at 60 11 xnet:netcable_red
block_at 61 11 xnet:connector_red
block_at 62 11 minecraft:chest
ctl command "execute in minecraft:the_end run setblock 58 101 11 xnet:controller" >/dev/null
block_at 50 12 minecraft:chest
block_at 51 12 xnet:connector_routing
block_at 52 12 xnet:netcable_routing
block_at 53 12 xnet:netcable_routing
block_at 54 12 xnet:connector_routing
block_at 55 12 minecraft:chest
ctl command "execute in minecraft:the_end run setblock 51 101 12 xnet:controller" >/dev/null
ctl wait 8
for spec in "51 10 xnet:connector_yellow" "52 10 xnet:netcable_yellow" "58 10 xnet:connector_green" "59 10 xnet:netcable_green" "51 12 xnet:connector_routing" "52 12 xnet:netcable_routing"; do
    set -- $spec
    state=$(ctl block "$1" 100 "$2" | jq -r '.state // .name // "unknown"')
    case "$state" in "$3"*) ;; *) fail "the block at $1,100,$2 did not register as $3: $state" ;; esac
done
say "xnet info 51 101 10"; ctl wait 3 >/dev/null
ylines=$(ctl messages 12 | jq -r '.chat[]' | grep "at 51,101,10:" | head -8)
echo "$ylines" | sed 's/^/  /'
echo "$ylines" | grep -q "colour yellow" || fail "the yellow controller did not inherit the yellow colour: $ylines"
echo "$ylines" | grep -q "52,100,11" && fail "the yellow controller's network includes the touching blue cable: $ylines"
say "xnet info 51 101 11"; ctl wait 3 >/dev/null
blines2=$(ctl messages 12 | jq -r '.chat[]' | grep "at 51,101,11:" | head -8)
echo "$blines2" | sed 's/^/  /'
echo "$blines2" | grep -q "colour blue" || fail "the new blue controller did not inherit the blue colour: $blines2"
echo "$blines2" | grep -q "52,100,10" && fail "the new blue controller's network includes the touching yellow cable: $blines2"
say "xnet info 58 101 10"; ctl wait 3 >/dev/null
glines=$(ctl messages 12 | jq -r '.chat[]' | grep "at 58,101,10:" | head -8)
echo "$glines" | sed 's/^/  /'
echo "$glines" | grep -q "colour green" || fail "the green controller did not inherit the green colour: $glines"
echo "$glines" | grep -q "59,100,11" && fail "the green controller's network includes the touching red cable: $glines"
say "xnet info 51 101 12"; ctl wait 3 >/dev/null
rtlines=$(ctl messages 12 | jq -r '.chat[]' | grep "at 51,101,12:" | head -8)
echo "$rtlines" | sed 's/^/  /'
echo "$rtlines" | grep -q "colour routing" || fail "the routing controller did not inherit the routing colour: $rtlines"
echo "$rtlines" | grep -q "network 51,100,12 52,100,12 53,100,12 54,100,12" || fail "the routing controller's network is not exactly the routing run: $rtlines"
refill 50 100 10 64
refill 50 100 11 64
refill 57 100 10 64
refill 57 100 11 64
say "xnet channel 51 101 10 0 item"
ctl wait 2 >/dev/null
say "xnet connector 51 101 10 0 51 100 10 west ext"
ctl wait 2 >/dev/null
say "xnet connector 51 101 10 0 54 100 10 east ins"
ctl wait 2 >/dev/null
say "xnet channel 58 101 10 0 item"
ctl wait 2 >/dev/null
say "xnet connector 58 101 10 0 58 100 10 west ext"
ctl wait 2 >/dev/null
say "xnet connector 58 101 10 0 61 100 10 east ins"
ctl wait 3 >/dev/null
expect_info 51 101 10 "51,100,10 west extract, 1 item every 10 ticks"
expect_info 58 101 10 "58,100,10 west extract, 1 item every 10 ticks"
charge_xnet 51 101 10 120
drain_frozen 51 101 10
yellow_moved=$(count 55 100 10 minecraft:stone)
blue2_count=$(count 55 100 11 minecraft:stone)
echo "  yellow window: yellow sink $yellow_moved stone, blue sink $blue2_count stone (touching networks)"
if [ "$SELFTEST" = colours2 ]; then
    fail "SELFTEST: the yellow channel moved $yellow_moved stone into its own sink while the blue sink held $blue2_count stone in the same window, so the check is alive"
fi
[ "$yellow_moved" = 10 ] || fail "the yellow extractor moved $yellow_moved stone in the 100-tick window, expected exactly 10"
[ "$blue2_count" = 0 ] || fail "the blue sink gained $blue2_count stone from the yellow channel (networks joined across colours)"
[ "$(count 50 100 10 minecraft:stone)" = 54 ] || fail "the yellow source did not lose exactly 10 stone"
[ "$(count 50 100 11 minecraft:stone)" = 64 ] || fail "the blue source lost stone to the yellow channel ($(count 50 100 11 minecraft:stone) left)"
charge_xnet 58 101 10 120
drain_frozen 58 101 10
green_moved=$(count 62 100 10 minecraft:stone)
red2_count=$(count 62 100 11 minecraft:stone)
echo "  green window: green sink $green_moved stone, red sink $red2_count stone (touching networks)"
[ "$green_moved" = 10 ] || fail "the green extractor moved $green_moved stone in the 100-tick window, expected exactly 10"
[ "$red2_count" = 0 ] || fail "the red sink gained $red2_count stone from the green channel (networks joined across colours)"
[ "$(count 57 100 10 minecraft:stone)" = 54 ] || fail "the green source did not lose exactly 10 stone"
[ "$(count 57 100 11 minecraft:stone)" = 64 ] || fail "the red source lost stone to the green channel ($(count 57 100 11 minecraft:stone) left)"

echo "== Y: the advanced yellow connector touches blue (advancedcolours) =="
# Advanced-yellow z=10 x14-19 against blue z=11 x14-19; an advanced
# routing run z=12 x14-19 touching the blue row. Controllers sit above
# their west connectors. The advanced extractor runs at the 5-tick
# floor: a frozen 140 FE window (100 paid ticks + 20 ops x 2) moves
# exactly 20 stone into the yellow sink and none into blue.
block_at 14 10 minecraft:chest
block_at 15 10 xnet:advanced_connector_yellow
block_at 16 10 xnet:netcable_yellow
block_at 17 10 xnet:netcable_yellow
block_at 18 10 xnet:connector_yellow
block_at 19 10 minecraft:chest
ctl command "execute in minecraft:the_end run setblock 15 101 10 xnet:controller" >/dev/null
block_at 14 11 minecraft:chest
block_at 15 11 xnet:connector
block_at 16 11 xnet:netcable
block_at 17 11 xnet:netcable
block_at 18 11 xnet:connector
block_at 19 11 minecraft:chest
ctl command "execute in minecraft:the_end run setblock 15 101 11 xnet:controller" >/dev/null
block_at 14 12 minecraft:chest
block_at 15 12 xnet:advanced_connector_routing
block_at 16 12 xnet:netcable_routing
block_at 17 12 xnet:netcable_routing
block_at 18 12 xnet:connector_routing
block_at 19 12 minecraft:chest
ctl command "execute in minecraft:the_end run setblock 15 101 12 xnet:controller" >/dev/null
ctl wait 8
for spec in "15 10 xnet:advanced_connector_yellow" "18 10 xnet:connector_yellow" "15 12 xnet:advanced_connector_routing" "16 12 xnet:netcable_routing"; do
    set -- $spec
    state=$(ctl block "$1" 100 "$2" | jq -r '.state // .name // "unknown"')
    case "$state" in "$3"*) ;; *) fail "the block at $1,100,$2 did not register as $3: $state" ;; esac
done
say "xnet info 15 101 10"; ctl wait 3 >/dev/null
aylines=$(ctl messages 12 | jq -r '.chat[]' | grep "at 15,101,10:" | head -8)
echo "$aylines" | sed 's/^/  /'
echo "$aylines" | grep -q "colour yellow" || fail "the advanced yellow controller did not inherit the yellow colour: $aylines"
echo "$aylines" | grep -q "16,100,11" && fail "the advanced yellow network includes the touching blue cable: $aylines"
say "xnet info 15 101 12"; ctl wait 3 >/dev/null
artlines=$(ctl messages 12 | jq -r '.chat[]' | grep "at 15,101,12:" | head -8)
echo "$artlines" | sed 's/^/  /'
echo "$artlines" | grep -q "colour routing" || fail "the advanced routing controller did not inherit the routing colour: $artlines"
echo "$artlines" | grep -q "network 15,100,12 16,100,12 17,100,12 18,100,12" || fail "the advanced routing network is not exactly its own run: $artlines"
refill 14 100 10 64
refill 14 100 11 64
say "xnet channel 15 101 10 0 item"
ctl wait 2 >/dev/null
say "xnet connector 15 101 10 0 15 100 10 west ext"
ctl wait 2 >/dev/null
say "xnet speed 15 101 10 0 15 100 10 west 5"
ctl wait 2 >/dev/null
say "xnet connector 15 101 10 0 18 100 10 east ins"
ctl wait 3 >/dev/null
expect_info 15 101 10 "15,100,10 west extract, 1 item every 5 ticks"
charge_xnet 15 101 10 140
drain_frozen 15 101 10
adv_yellow_moved=$(count 19 100 10 minecraft:stone)
blue3_count=$(count 19 100 11 minecraft:stone)
echo "  advanced yellow window: yellow sink $adv_yellow_moved stone in 20 paid operations at 5 ticks, blue sink $blue3_count stone (touching networks)"
if [ "$SELFTEST" = advancedcolours ]; then
    fail "SELFTEST: the advanced yellow extractor moved $adv_yellow_moved stone at the 5-tick floor while the blue sink held $blue3_count stone in the same window, so the check is alive"
fi
[ "$adv_yellow_moved" = 20 ] || fail "the advanced yellow extractor moved $adv_yellow_moved stone in the 100-tick window, expected exactly 20"
[ "$blue3_count" = 0 ] || fail "the blue sink gained $blue3_count stone from the advanced yellow channel (networks joined across colours)"
[ "$(count 14 100 10 minecraft:stone)" = 44 ] || fail "the yellow source did not lose exactly 20 stone"
[ "$(count 14 100 11 minecraft:stone)" = 64 ] || fail "the blue source lost stone to the advanced yellow channel ($(count 14 100 11 minecraft:stone) left)"
# The advanced yellow connector's own buffer holds exactly its capacity.
say "xnet charge 15 100 10 600000"
ctl wait 5 >/dev/null
expect_chat "charged 15,100,10 with 500000 FE (500000 FE stored)"
say "xnet info 15 100 10"
ctl wait 3 >/dev/null
alines=$(ctl messages 12 | jq -r '.chat[]' | grep "at 15,100,10:" | head -8)
echo "$alines" | sed 's/^/  /'
echo "$alines" | grep -q "energy 500000/500000 FE" || fail "the advanced yellow buffer did not parse at exactly 500000/500000 FE"
say "xnet charge 15 100 10 1"
ctl wait 3 >/dev/null
expect_chat "charged 15,100,10 with 0 FE (500000 FE stored)"
echo "  advanced yellow buffer: 500000/500000 FE parsed, overcharge refused"

echo "== Z: a router bridges routing to the published colour (routers) =="
# Blue z=10 and red z=12 networks each hold only an inserter entry;
# the routing network z=11 holds only the extractor. Routers above the
# west cables publish: blue pair blue, red pair red. With the routing
# router publishing blue, the routing channel's routed inserter is the
# blue sink: a frozen 120 FE window moves exactly 10 there and none to
# red. Switching the routing router to red moves the next window to
# the red sink exactly, blue unchanged.
block_at 20 10 minecraft:chest
block_at 21 10 xnet:connector
block_at 22 10 xnet:netcable
block_at 23 10 xnet:netcable
block_at 24 10 xnet:connector
block_at 25 10 minecraft:chest
ctl command "execute in minecraft:the_end run setblock 21 101 10 xnet:controller" >/dev/null
ctl command "execute in minecraft:the_end run setblock 22 101 10 xnet:router" >/dev/null
block_at 20 11 minecraft:chest
block_at 21 11 xnet:connector_routing
block_at 22 11 xnet:netcable_routing
block_at 23 11 xnet:netcable_routing
block_at 24 11 xnet:connector_routing
block_at 25 11 minecraft:chest
ctl command "execute in minecraft:the_end run setblock 21 101 11 xnet:controller" >/dev/null
ctl command "execute in minecraft:the_end run setblock 22 101 11 xnet:router" >/dev/null
block_at 20 12 minecraft:chest
block_at 21 12 xnet:connector_red
block_at 22 12 xnet:netcable_red
block_at 23 12 xnet:netcable_red
block_at 24 12 xnet:connector_red
block_at 25 12 minecraft:chest
ctl command "execute in minecraft:the_end run setblock 21 101 12 xnet:controller" >/dev/null
ctl command "execute in minecraft:the_end run setblock 22 101 12 xnet:router" >/dev/null
ctl wait 8
for spec in "22 10 xnet:router" "22 11 xnet:router" "22 12 xnet:router"; do
    set -- $spec
    state=$(ctl block "$1" 101 "$2" | jq -r '.state // .name // "unknown"')
    case "$state" in "$3"*) ;; *) fail "the block at $1,101,$2 did not register as $3: $state" ;; esac
done
state=$(ctl block 21 100 11 | jq -r '.state // .name // "unknown"')
case "$state" in xnet:connector_routing*) ;; *) fail "the routing connector did not register: $state" ;; esac
say "xnet channel 21 101 10 0 item"
ctl wait 2 >/dev/null
say "xnet connector 21 101 10 0 24 100 10 east ins"
ctl wait 2 >/dev/null
say "xnet channel 21 101 12 0 item"
ctl wait 2 >/dev/null
say "xnet connector 21 101 12 0 24 100 12 east ins"
ctl wait 2 >/dev/null
say "xnet channel 21 101 11 0 item"
ctl wait 2 >/dev/null
say "xnet connector 21 101 11 0 21 100 11 west ext"
ctl wait 3 >/dev/null
say "xnet publish 22 101 10 blue"
ctl wait 2 >/dev/null
say "xnet publish 22 101 11 blue"
ctl wait 2 >/dev/null
say "xnet publish 22 101 12 red"
ctl wait 3 >/dev/null
expect_info 22 101 11 "published blue"
expect_info 22 101 10 "published blue"
expect_info 22 101 12 "published red"
refill 20 100 11 64
charge_xnet 21 101 11 120
drain_frozen 21 101 11
routed_blue=$(count 25 100 10 minecraft:stone)
routed_red=$(count 25 100 12 minecraft:stone)
echo "  routed window (blue published): blue sink $routed_blue stone, red sink $routed_red stone"
if [ "$SELFTEST" = routers ]; then
    fail "SELFTEST: the routing channel published blue moved $routed_blue stone into the blue sink while the red sink held $routed_red stone in the same window, so the check is alive"
fi
[ "$routed_blue" = 10 ] || fail "the routed blue sink gained $routed_blue stone, expected exactly 10 through routing"
[ "$routed_red" = 0 ] || fail "the red sink gained $routed_red stone while blue was published (bridge crossed colours)"
[ "$(count 20 100 11 minecraft:stone)" = 54 ] || fail "the routing source did not lose exactly 10 stone"
[ "$(count 20 100 10 minecraft:stone)" = 0 ] || fail "the blue source chest was touched ($(count 20 100 10 minecraft:stone) stone)"
say "xnet publish 22 101 11 red"
ctl wait 3 >/dev/null
expect_info 22 101 11 "published red"
charge_xnet 21 101 11 120
drain_frozen 21 101 11
switched_red=$(count 25 100 12 minecraft:stone)
echo "  routed window (switched to red): red sink $switched_red stone, blue sink still $(count 25 100 10 minecraft:stone) stone"
[ "$switched_red" = 10 ] || fail "after the switch the red sink gained $switched_red stone, expected exactly 10"
[ "$(count 25 100 10 minecraft:stone)" = 10 ] || fail "the blue sink changed after the switch ($(count 25 100 10 minecraft:stone))"
[ "$(count 20 100 11 minecraft:stone)" = 44 ] || fail "the routing source did not lose exactly 10 more stone"

echo "== AA: wireless publish bridges routing with no wired path (wireless) =="
# Blue z=10 and red z=12 networks hold only inserter entries and NO
# wired router; each has a wireless router above its west cable with a
# tier-1 antenna stack (base + one antenna, range 100). The routing
# network z=11 holds only the extractor, a wired router, and a wireless
# router publishing alongside it. Publishing blue on both wireless
# routers bridges the routing channel to the blue sink: exactly 10 in
# a frozen window, red 0. Switching the routing-side wireless router
# (and the wired router) to red moves the next window exactly to red.
block_at 26 10 minecraft:chest
block_at 27 10 xnet:connector
block_at 28 10 xnet:netcable
block_at 29 10 xnet:netcable
block_at 30 10 xnet:connector
block_at 31 10 minecraft:chest
ctl command "execute in minecraft:the_end run setblock 27 101 10 xnet:controller" >/dev/null
ctl command "execute in minecraft:the_end run setblock 28 101 10 xnet:wireless_router" >/dev/null
ctl command "execute in minecraft:the_end run setblock 28 102 10 xnet:antenna_base" >/dev/null
ctl command "execute in minecraft:the_end run setblock 28 103 10 xnet:antenna" >/dev/null
block_at 26 11 minecraft:chest
block_at 27 11 xnet:connector_routing
block_at 28 11 xnet:netcable_routing
block_at 29 11 xnet:netcable_routing
block_at 30 11 xnet:connector_routing
block_at 31 11 minecraft:chest
ctl command "execute in minecraft:the_end run setblock 27 101 11 xnet:controller" >/dev/null
ctl command "execute in minecraft:the_end run setblock 28 101 11 xnet:router" >/dev/null
ctl command "execute in minecraft:the_end run setblock 29 101 11 xnet:wireless_router" >/dev/null
ctl command "execute in minecraft:the_end run setblock 29 102 11 xnet:antenna_base" >/dev/null
ctl command "execute in minecraft:the_end run setblock 29 103 11 xnet:antenna" >/dev/null
block_at 26 12 minecraft:chest
block_at 27 12 xnet:connector_red
block_at 28 12 xnet:netcable_red
block_at 29 12 xnet:netcable_red
block_at 30 12 xnet:connector_red
block_at 31 12 minecraft:chest
ctl command "execute in minecraft:the_end run setblock 27 101 12 xnet:controller" >/dev/null
ctl command "execute in minecraft:the_end run setblock 28 101 12 xnet:wireless_router" >/dev/null
ctl command "execute in minecraft:the_end run setblock 28 102 12 xnet:antenna_base" >/dev/null
ctl command "execute in minecraft:the_end run setblock 28 103 12 xnet:antenna" >/dev/null
ctl wait 8
for spec in "28 10 xnet:wireless_router" "29 11 xnet:wireless_router" "28 12 xnet:wireless_router" "28 11 xnet:router"; do
    set -- $spec
    state=$(ctl block "$1" 101 "$2" | jq -r '.state // .name // "unknown"')
    case "$state" in "$3"*) ;; *) fail "the block at $1,101,$2 did not register as $3: $state" ;; esac
done
state=$(ctl block 28 103 10 | jq -r '.state // .name // "unknown"')
case "$state" in xnet:antenna*) ;; *) fail "the antenna did not register: $state" ;; esac
say "xnet channel 27 101 10 0 item"
ctl wait 2 >/dev/null
say "xnet connector 27 101 10 0 30 100 10 east ins"
ctl wait 2 >/dev/null
say "xnet channel 27 101 12 0 item"
ctl wait 2 >/dev/null
say "xnet connector 27 101 12 0 30 100 12 east ins"
ctl wait 2 >/dev/null
say "xnet channel 27 101 11 0 item"
ctl wait 2 >/dev/null
say "xnet connector 27 101 11 0 27 100 11 west ext"
ctl wait 3 >/dev/null
# The Z routers still publish blue/red on their nets; unpublish them so
# this phase's sinks are the only routed destinations (plan order would
# otherwise send every item to the Z sinks first).
say "xnet publish 22 101 10 none"
ctl wait 2 >/dev/null
say "xnet publish 22 101 12 none"
ctl wait 2 >/dev/null
say "xnet publish 28 101 10 blue"
ctl wait 2 >/dev/null
say "xnet publish 29 101 11 blue"
ctl wait 2 >/dev/null
say "xnet publish 28 101 11 blue"
ctl wait 2 >/dev/null
say "xnet publish 28 101 12 red"
ctl wait 3 >/dev/null
expect_info 28 101 10 "published blue, antenna range 100"
expect_info 29 101 11 "published blue, antenna range 100"
refill 26 100 11 64
charge_wireless 29 101 11 1000
charge_xnet 27 101 11 120
drain_frozen 27 101 11
wireless_blue=$(count 31 100 10 minecraft:stone)
wireless_red=$(count 31 100 12 minecraft:stone)
echo "  wireless window (blue published): blue sink $wireless_blue stone, red sink $wireless_red stone"
if [ "$SELFTEST" = wireless ]; then
    fail "SELFTEST: the wirelessly published blue bridge moved $wireless_blue stone into the blue sink while the red sink held $wireless_red stone in the same window, so the check is alive"
fi
[ "$wireless_blue" = 10 ] || fail "the wirelessly bridged blue sink gained $wireless_blue stone, expected exactly 10"
[ "$wireless_red" = 0 ] || fail "the red sink gained $wireless_red stone while blue was published wirelessly"
[ "$(count 26 100 11 minecraft:stone)" = 54 ] || fail "the routing source did not lose exactly 10 stone"
[ "$(count 26 100 10 minecraft:stone)" = 0 ] || fail "the blue source chest was touched ($(count 26 100 10 minecraft:stone) stone)"
say "xnet publish 29 101 11 red"
ctl wait 2 >/dev/null
say "xnet publish 28 101 11 red"
ctl wait 3 >/dev/null
expect_info 29 101 11 "published red, antenna range 100"
charge_wireless 29 101 11 1000
charge_xnet 27 101 11 120
drain_frozen 27 101 11
wireless_red2=$(count 31 100 12 minecraft:stone)
echo "  wireless window (switched to red): red sink $wireless_red2 stone, blue sink still $(count 31 100 10 minecraft:stone) stone"
[ "$wireless_red2" = 10 ] || fail "after the wireless switch the red sink gained $wireless_red2 stone, expected exactly 10"
[ "$(count 31 100 10 minecraft:stone)" = 10 ] || fail "the blue sink changed after the wireless switch ($(count 31 100 10 minecraft:stone))"
[ "$(count 26 100 11 minecraft:stone)" = 44 ] || fail "the routing source did not lose exactly 10 more stone"

# Owner pairing (0.2.49): a wireless publication is filed under its
# owner (upstream XNetWirelessChannels' WirelessChannelKey(name, type,
# owner); a public router files under no owner), and a router sees the
# public channels plus its own owner's, never another owner's. The blue
# publisher and the routing-side puller are both alice first, so the
# window moves 10; re-owning the puller to bob hides the private
# publication (0); making the publication public reaches bob again (10);
# re-owning the puller back to alice restores the private pairing (10).
say "xnet publish 28 101 12 none"
ctl wait 2 >/dev/null
# The wired router on the routing network keeps publishing blue: it is the
# routing channel's colour gate, and the wireless pair is the only bridge
# to the blue network's inserter (no wired router stands on the blue net).
say "xnet publish 28 101 11 blue"
ctl wait 2 >/dev/null
say "xnet owner 28 101 10 alice"
ctl wait 2 >/dev/null
say "xnet owner 29 101 11 alice"
ctl wait 2 >/dev/null
say "xnet access 28 101 10 private"
ctl wait 2 >/dev/null
say "xnet access 29 101 11 private"
ctl wait 2 >/dev/null
say "xnet publish 29 101 11 blue"
ctl wait 3 >/dev/null
expect_info 28 101 10 "owner alice, private"
expect_info 29 101 11 "owner alice, private"
aa_blue0=$(count 31 100 10 minecraft:stone)
refill 26 100 11 64
charge_wireless 29 101 11 1000
charge_xnet 27 101 11 120
drain_frozen 27 101 11
owner_moved=$(( $(count 31 100 10 minecraft:stone) - aa_blue0 ))
echo "  owner window (alice publication, alice router): blue sink +$owner_moved stone"
[ "$owner_moved" = 10 ] || fail "the owner's wireless publication moved $owner_moved stone, expected exactly 10"
say "xnet owner 29 101 11 bob"
ctl wait 2 >/dev/null
expect_info 29 101 11 "owner bob, private"
aa_blue1=$(count 31 100 10 minecraft:stone)
refill 26 100 11 64
charge_wireless 29 101 11 1000
charge_xnet 27 101 11 120
drain_frozen 27 101 11
guest_moved=$(( $(count 31 100 10 minecraft:stone) - aa_blue1 ))
echo "  guest window (alice publication, bob router): blue sink +$guest_moved stone"
if [ "$SELFTEST" = wirelessowner ]; then
    [ "$guest_moved" != 0 ] || fail "SELFTEST: the guest-owned router moved $guest_moved stone while the owner's private publication was in reach, so the check is alive"
fi
[ "$guest_moved" = 0 ] || fail "a guest-owned router reached the owner's private publication ($guest_moved stone)"
say "xnet access 28 101 10 public"
ctl wait 2 >/dev/null
aa_blue2=$(count 31 100 10 minecraft:stone)
refill 26 100 11 64
charge_wireless 29 101 11 1000
charge_xnet 27 101 11 120
drain_frozen 27 101 11
public_moved=$(( $(count 31 100 10 minecraft:stone) - aa_blue2 ))
echo "  public window (public publication, bob router): blue sink +$public_moved stone"
[ "$public_moved" = 10 ] || fail "a public wireless publication moved $public_moved stone for a guest, expected exactly 10"
say "xnet access 28 101 10 private"
ctl wait 2 >/dev/null
say "xnet owner 29 101 11 alice"
ctl wait 2 >/dev/null
aa_blue3=$(count 31 100 10 minecraft:stone)
refill 26 100 11 64
charge_wireless 29 101 11 1000
charge_xnet 27 101 11 120
drain_frozen 27 101 11
reown_moved=$(( $(count 31 100 10 minecraft:stone) - aa_blue3 ))
echo "  re-owned window (alice publication, alice router): blue sink +$reown_moved stone"
[ "$reown_moved" = 10 ] || fail "after re-owning, the wireless publication moved $reown_moved stone, expected exactly 10"
# A frame of the wireless routers and their antenna stacks for the visual
# check; the owner/access state itself is text (chat readback), not rendered.
ctl command "execute in minecraft:the_end run tp @s 30.5 101 14.5" >/dev/null
ctl wait 8
ctl look-at block 29 102 11 >/dev/null
ctl wait 5
ctl screenshot "${SHOT_DIR:-$(dirname "$SOCK")}/xnet-wirelessowner.png" >/dev/null
echo "  screenshot: ${SHOT_DIR:-$(dirname "$SOCK")}/xnet-wirelessowner.png"
# Restore the publications D relaunches into (both routing-side routers
# published red, as the switch above left them).
say "xnet publish 29 101 11 red"
ctl wait 2 >/dev/null
say "xnet publish 28 101 11 red"
ctl wait 3 >/dev/null

echo "== AA2: the wireless router's own FE buffer funds its publication (wirelesscost) =="
# Upstream's wireless router pays Config.wirelessRouterRfPerChannel (20 FE at
# tier 1) from its own 100,000 FE buffer before it transmits a channel on every
# 10-tick publish cycle (TileEntityWirelessRouter.publishChannels). A fresh
# router holds no FE, so the same frozen controller window that moved 10 above
# moves nothing; after /xnet charge fills the router's buffer (the ENERGY
# capability a generator uses) the window moves exactly 10 again.
ctl command "execute in minecraft:the_end run setblock 29 101 11 minecraft:air" >/dev/null
ctl command "execute in minecraft:the_end run setblock 29 101 11 xnet:wireless_router" >/dev/null
ctl wait 5
say "xnet owner 29 101 11 alice"
ctl wait 2 >/dev/null
say "xnet access 29 101 11 private"
ctl wait 2 >/dev/null
say "xnet publish 29 101 11 blue"
ctl wait 2 >/dev/null
# The wired router on the routing network is the colour gate
# (`routed_entries` checks its published colour before the wireless
# cost path); AA restored it to red for D, so set it back to blue here.
say "xnet publish 28 101 11 blue"
ctl wait 3 >/dev/null
expect_info 29 101 11 "energy 0/100000 FE"
# A whole publish cycle between the last paid window and this one: the fresh
# router must not inherit the previous router's paid cycle.
ctl wait 10 >/dev/null
refill 26 100 11 64
aa2_empty=$(count 31 100 10 minecraft:stone)
charge_xnet 27 101 11 120
drain_frozen 27 101 11
drained_moved=$(( $(count 31 100 10 minecraft:stone) - aa2_empty ))
echo "  wireless cost window (router buffer empty): blue sink +$drained_moved stone"
if [ "$SELFTEST" = wirelesscost ]; then
    [ "$drained_moved" != 0 ] || fail "SELFTEST: the wireless router with an empty FE buffer still moved $drained_moved stone, so the check is alive"
fi
[ "$drained_moved" = 0 ] || fail "the wireless router published with an empty FE buffer ($drained_moved stone moved)"
# The controller is drained, so nothing ticks: the 120 FE charge is exact.
say "xnet charge 29 101 11 120"
ctl wait 3 >/dev/null
expect_chat "charged 29,101,11 with 120 FE (120 FE stored)"
expect_info 29 101 11 "energy 120/100000 FE"
charge_wireless 29 101 11 500
refill 26 100 11 64
aa2_charged=$(count 31 100 10 minecraft:stone)
charge_xnet 27 101 11 120
drain_frozen 27 101 11
charged_moved=$(( $(count 31 100 10 minecraft:stone) - aa2_charged ))
echo "  wireless cost window (router charged): blue sink +$charged_moved stone"
[ "$charged_moved" = 10 ] || fail "the charged wireless router moved $charged_moved stone, expected exactly 10"
# Leave both routers as D relaunches them: alice's private red publication.
say "xnet owner 29 101 11 alice"
ctl wait 2 >/dev/null
say "xnet access 29 101 11 private"
ctl wait 2 >/dev/null
say "xnet publish 29 101 11 red"
ctl wait 2 >/dev/null
say "xnet publish 28 101 11 red"
ctl wait 3 >/dev/null

echo "== AB: a facaded cable still routes its colour (facades) =="
# Blue z=10 x32-37 against an inert red row z=11; the west cable is
# facaded (colour kept, mimic saved, rendering not modelled). A frozen
# 120 FE window moves exactly 10 into the blue sink, red sink 0.
block_at 32 10 minecraft:chest
block_at 33 10 xnet:connector
block_at 34 10 xnet:netcable
block_at 35 10 xnet:netcable
block_at 36 10 xnet:connector
block_at 37 10 minecraft:chest
ctl command "execute in minecraft:the_end run setblock 33 101 10 xnet:controller" >/dev/null
block_at 32 11 minecraft:chest
block_at 33 11 xnet:connector_red
block_at 34 11 xnet:netcable_red
block_at 35 11 xnet:netcable_red
block_at 36 11 xnet:connector_red
block_at 37 11 minecraft:chest
ctl wait 8
say "xnet channel 33 101 10 0 item"
ctl wait 2 >/dev/null
say "xnet connector 33 101 10 0 33 100 10 west ext"
ctl wait 2 >/dev/null
say "xnet connector 33 101 10 0 36 100 10 east ins"
ctl wait 3 >/dev/null
say "xnet facade 34 100 10 blue minecraft:stone"
ctl wait 3 >/dev/null
expect_chat "facade at 34,100,10 fitted for colour blue mimicking minecraft:stone"
expect_info 34 100 10 "colour blue mimicking minecraft:stone"
state=$(ctl block 34 100 10 | jq -r '.state // .name // "unknown"')
echo "  facaded cable at 34,100,10: $state"
case "$state" in xnet:facade*) ;; *) fail "the facade did not fit at 34,100,10: $state" ;; esac
expect_info 33 101 10 "network 33,100,10 34,100,10 35,100,10 36,100,10, colour blue"
refill 32 100 10 64
charge_xnet 33 101 10 120
drain_frozen 33 101 10
facade_moved=$(count 37 100 10 minecraft:stone)
facade_red=$(count 37 100 11 minecraft:stone)
echo "  facade window: blue sink $facade_moved stone, red sink $facade_red stone"
if [ "$SELFTEST" = facades ]; then
    fail "SELFTEST: the facaded blue cable moved $facade_moved stone into its sink while the red sink held $facade_red stone in the same window, so the check is alive"
fi
[ "$facade_moved" = 10 ] || fail "the facaded cable moved $facade_moved stone, expected exactly 10"
[ "$facade_red" = 0 ] || fail "the red sink gained $facade_red stone through the facaded blue cable"
[ "$(count 32 100 10 minecraft:stone)" = 54 ] || fail "the blue source did not lose exactly 10 stone"

echo "== AC: a redstone proxy drives a neighbour lamp (proxy) =="
# Proxy (updating variant) above a redstone lamp; a second lamp under a
# plain stone block is the dark differential. Level 7 lights the first
# lamp exactly; clearing to 0 darkens it; the stone lamp never lights.
block_at 48 10 minecraft:redstone_lamp
ctl command "execute in minecraft:the_end run setblock 48 101 10 xnet:redstone_proxy_upd" >/dev/null
block_at 49 10 minecraft:redstone_lamp
ctl command "execute in minecraft:the_end run setblock 49 101 10 minecraft:stone" >/dev/null
ctl wait 6
ls1=$(ctl block 48 100 10 | jq -r '.state // .name // "unknown"')
case "$ls1" in *lit=false*) ;; *) fail "the lamp started lit: $ls1" ;; esac
say "xnet proxy 48 101 10 7"
ctl wait 12 >/dev/null
expect_info 48 101 10 "level 7"
ls1=$(ctl block 48 100 10 | jq -r '.state // .name // "unknown"')
ls2=$(ctl block 49 100 10 | jq -r '.state // .name // "unknown"')
echo "  proxy level 7: lamp $ls1 ; stone-differential lamp $ls2"
case "$ls1" in *lit=true*) ;; *) fail "the proxy at level 7 did not light its lamp: $ls1" ;; esac
case "$ls2" in *lit=false*) ;; *) fail "the stone differential lamp lit: $ls2" ;; esac
say "xnet proxy 48 101 10 0"
ctl wait 12 >/dev/null
expect_info 48 101 10 "level 0"
ls1=$(ctl block 48 100 10 | jq -r '.state // .name // "unknown"')
echo "  proxy cleared: lamp $ls1"
case "$ls1" in *lit=false*) ;; *) fail "the cleared proxy left its lamp lit: $ls1" ;; esac

echo "== AD: the controller screen lists channels and cycles a kind (screens) =="
# Dedicated net z=12 x44-49, controller above the west connector.
# Channel 0 is configured item/ext+ins by command first; the screen
# must parse exactly that, and one click on slot 0 cycles it to energy
# (info then shows the change, menu redraws to the redstone slot).
block_at 44 12 minecraft:chest
block_at 45 12 xnet:connector
block_at 46 12 xnet:netcable
block_at 47 12 xnet:netcable
block_at 48 12 xnet:connector
block_at 49 12 minecraft:chest
ctl command "execute in minecraft:the_end run setblock 45 101 12 xnet:controller" >/dev/null
ctl wait 8
say "xnet channel 45 101 12 0 item"
ctl wait 2 >/dev/null
say "xnet connector 45 101 12 0 45 100 12 west ext"
ctl wait 2 >/dev/null
say "xnet connector 45 101 12 0 48 100 12 east ins"
ctl wait 3 >/dev/null
expect_info 45 101 12 "channel 0 item, 2 connector(s)"
ctl command "execute in minecraft:the_end run tp @s 45.5 102 12.5" >/dev/null
ctl wait 10
ctl look-at block 45 101 12 >/dev/null
ctl wait 5
ctl interact 45 101 12 >/dev/null
ctl wait 15
screen_json=$(ctl screen)
echo "  screen: $screen_json"
case "$screen_json" in *"XNet Controller"*) ;; *) fail "the controller screen did not open with its title (screen: $screen_json)" ;; esac
slot_item() { ctl screen | jq -r --argjson n "$1" '[.slots[] | select(.slot >= 300)] | sort_by(.slot)[$n].item // "none"'; }
s0=$(slot_item 0); s1=$(slot_item 1)
echo "  menu slots[0..1]: $s0 $s1"
[ "$s0" = "xnet:connector_blue" ] || fail "slot0 is $s0, expected xnet:connector_blue (channel 0 item)"
[ "$s1" = "none" ] || fail "slot1 is $s1, expected none (channel 1 unused)"
ctl screenshot "${SHOT_DIR:-$(dirname "$SOCK")}/xnet-screens.png" >/dev/null
echo "  screenshot: ${SHOT_DIR:-$(dirname "$SOCK")}/xnet-screens.png"
ch0_slot=$(ctl screen | jq -r '[.slots[] | select(.item == "xnet:connector_blue")] | first | .slot // -1')
[ "$ch0_slot" != "-1" ] || fail "no channel-0 item slot to click in the controller screen"
ctl click-slot "$ch0_slot" >/dev/null
ctl wait 15
s0_after=$(slot_item 0)
echo "  menu slot0 after click: $s0_after"
if [ "$SELFTEST" = screens ]; then
    fail "SELFTEST: after the slot click the screen slot0 shows $s0_after, so the check is alive"
fi
[ "$s0_after" = "minecraft:redstone" ] || fail "the menu did not redraw after the cycle click (slot0=$s0_after, expected minecraft:redstone for energy)"
expect_info 45 101 12 "channel 0 energy, 0 connector(s)"
ctl close >/dev/null
ctl wait 5

echo "== AF: the connector name is saved and read back (name) =="
# Upstream writes ConnectorData.name from GuiConnector's text field; the
# pin's server-built menu carries clicks only, so /xnet name is the port's
# GUI stand-in (gate: ports/_shared/evidence/xnet-namefield/gate.log). The
# name is saved on the connector's block entity; D proves it survives the
# relaunch, and the second connector is the unnamed differential.
say "xnet name 1 100 0 Main Intake"
ctl wait 3 >/dev/null
expect_info 1 100 0 "name Main Intake"
expect_info 4 100 0 "name none"
name_read=$(ctl messages 12 | jq -r '.chat[]' | grep "at 1,100,0: name" | head -1)
echo "  name read back: $name_read"
if [ "$SELFTEST" = name ]; then
    fail "SELFTEST: the connector at 1,100,0 reads back '$name_read' after /xnet name, so the check is alive"
fi
say "xnet name 1 100 0 -"
ctl wait 3 >/dev/null
expect_info 1 100 0 "name none"
say "xnet name 1 100 0 Main Intake"
ctl wait 3 >/dev/null

echo "== D: the channel, its sides and its interval survive a relaunch =="
ctl quit >/dev/null
sleep 2
launch
expect_info 1 100 1 "channel 0 item, 2 connector(s)"
# The channel name set in AX is saved with the channel on the controller's
# block entity (`ChannelInfo.channelName`, the codec's `name` field).
expect_info 1 100 1 "channel 0 item, 2 connector(s), priority, named Intake"
expect_info 1 100 1 "1,100,0 west extract, 1 item every 10 ticks"
expect_info 1 100 1 "4,100,0 east insert, 1 item every 10 ticks"
# The connector name set in AF survived the relaunch too (saved on the
# connector's block entity), and the unnamed connector is still unnamed.
expect_info 1 100 0 "name Main Intake"
expect_info 4 100 0 "name none"
# AV left the west side disabled: the six-bit mask is saved on the connector's
# block entity as well, so it reads back after the relaunch (upstream's
# ConnectorData is saved data). Then restore it for the legs below.
expect_info 1 100 0 "west=false"
say "xnet side 1 100 0 west on"
ctl wait 3 >/dev/null
before=$(count 5 100 0 minecraft:stone)
refill 0 100 0 4
for _ in $(seq 1 60); do
    [ "$(count 5 100 0 minecraft:stone)" = $(( before + 4 )) ] && break
    ctl wait 20 >/dev/null
done
echo "  after the relaunch: target $(count 5 100 0 minecraft:stone) (expected $(( before + 4 )))"
[ "$(count 5 100 0 minecraft:stone)" = $(( before + 4 )) ] || fail "the channel did not keep working across the relaunch"

# Slice 2's settings survive the same relaunch: 16 an operation, round robin.
expect_info 37 100 1 "channel 0 item, 3 connector(s), roundrobin"
expect_info 37 100 1 "37,100,0 west extract, 16 items every 10 ticks, priority 0, filter all, count"
before=$(( $(count 41 100 0 minecraft:stone) + $(count 38 100 2 minecraft:stone) ))
refill 36 100 0 4
for _ in $(seq 1 60); do
    [ $(( $(count 41 100 0 minecraft:stone) + $(count 38 100 2 minecraft:stone) )) = $(( before + 4 )) ] && break
    ctl wait 20 >/dev/null
done
after=$(( $(count 41 100 0 minecraft:stone) + $(count 38 100 2 minecraft:stone) ))
echo "  after the relaunch the count-mode channel moved $(( after - before )) (expected 4)"
[ "$after" = $(( before + 4 )) ] || fail "the count-mode channel did not keep working across the relaunch"

# The energy channel's kind, sides and rates survive the same relaunch
# (only when its pair leg ran: the sibling-pin gate above).
if [ "${FLUX_OK:-0}" = 1 ]; then
expect_info 44 100 9 "channel 0 energy, 2 connector(s)"
expect_info 44 100 9 "44,100,8 west extract, 100 FE/tick, priority 0"
expect_info 44 100 9 "47,100,8 east insert, 100 FE/tick, priority 0"
fi

# The fluid channel's kind, sides, rates and interval survive it too.
if [ "${IF_OK:-0}" = 1 ]; then
expect_info 57 100 9 "channel 0 fluid, 2 connector(s)"
expect_info 57 100 9 "57,100,8 west extract, 1000 mB per operation every 20 ticks, priority 0"
expect_info 57 100 9 "60,100,8 east insert, 1000 mB per operation every 20 ticks, priority 0"
# The Q3 lane's distribution mode and its speed setting persist too.
expect_info 9 100 4 "channel 0 fluid, 3 connector(s), roundrobin"
expect_info 9 100 4 "9,100,5 west extract, 1000 mB per operation every 40 ticks, priority 0"
# The filter and minmax settings of the Q4 channel survive too.
expect_info 15 100 7 "18,100,8 east insert, 1000 mB per operation every 20 ticks, priority 0, filter all, minmax 500"
fi

# The logic channel's kind, sides, threshold and configured level survive it too
# (only when the ID legs ran: the sibling gate above).
if [ "${ID_OK:-0}" = 1 ]; then
expect_info 56 100 1 "channel 0 logic, 2 connector(s)"
expect_info 56 100 1 "56,100,0 west sensor rs gt 5"
expect_info 56 100 1 "59,100,0 east output 7 direct"
fi

# The advanced connector's channel, its 5-tick floor and its FE buffer survive it too.
expect_info 51 100 3 "channel 0 item, 2 connector(s)"
expect_info 51 100 3 "51,100,2 west extract, 1 item every 5 ticks"
expect_info 51 100 2 "energy 500000/500000 FE"

# The two colours' controllers, networks and inheritance survive it too.
expect_info 51 101 4 "colour red"
expect_info 51 101 4 "channel 0 item, 2 connector(s)"
expect_info 51 101 10 "colour yellow"
expect_info 51 101 10 "channel 0 item, 2 connector(s)"
expect_info 58 101 10 "colour green"
expect_info 51 101 12 "colour routing"
expect_info 15 101 10 "colour yellow"
expect_info 15 101 10 "15,100,10 west extract, 1 item every 5 ticks"
expect_info 15 100 10 "energy 500000/500000 FE"
expect_info 15 101 12 "colour routing"
expect_info 22 101 11 "published red"
expect_info 21 101 11 "colour routing"
expect_info 29 101 11 "published red, antenna range 100"
expect_info 28 101 10 "published blue, antenna range 100"
# The wireless owner and access set in AA are saved on the block entities
# too (upstream's WirelessChannelKey owner and WirelessRouterData).
expect_info 29 101 11 "owner alice, private"
expect_info 28 101 10 "owner alice, private"
expect_info 34 100 10 "colour blue mimicking minecraft:stone"
expect_info 48 101 10 "level 0"
expect_info 45 101 12 "channel 0 energy, 0 connector(s)"
expect_info 51 100 6 "colour blue"
expect_info 51 100 6 "channel 0 item, 2 connector(s)"

echo "== AE: the connector screen toggles a side (connector-screen) =="
# The A-phase west connector (1,100,0) carries channel 0 west extract.
# Its screen lists the six sides by their saved enabled mask; one click on
# the west slot toggles that side (parsed redraw + block state + info sides
# line), a second click restores it.
ctl command "execute in minecraft:the_end run tp @s 1.5 101 1.5" >/dev/null
ctl wait 10
ctl look-at block 1 100 0 >/dev/null
ctl wait 5
west_before=$(connector_side 1 0 west)
echo "  west enabled before: $west_before"
ctl interact 1 100 0 >/dev/null
ctl wait 15
screen_json=$(ctl screen)
echo "  screen: $screen_json"
case "$screen_json" in *"XNet Connector"*) ;; *) fail "the connector screen did not open with its title (screen: $screen_json)" ;; esac
slot_item() { ctl screen | jq -r --argjson n "$1" '[.slots[] | select(.slot >= 300)] | sort_by(.slot)[$n].item // "none"'; }
s_west=$(slot_item 4)
echo "  menu west slot (4): $s_west"
if [ "$west_before" = true ]; then want_west="minecraft:lime_dye"; want_after="minecraft:gray_dye"; want_after_state="west=false"; else want_west="minecraft:gray_dye"; want_after="minecraft:lime_dye"; want_after_state="west=true"; fi
[ "$s_west" = "$want_west" ] || fail "west slot is $s_west, expected $want_west for west=$west_before"
expect_info 1 100 0 "west=$west_before"
west_slot=$(ctl screen | jq -r '[.slots[] | select(.slot >= 300)] | sort_by(.slot)[4].slot // -1')
[ "$west_slot" != "-1" ] || fail "no west slot to click in the connector screen"
ctl click-slot "$west_slot" >/dev/null
ctl wait 15
s_west_after=$(slot_item 4)
west_after=$(connector_side 1 0 west)
west_arm_after=$(connector_arm 1 0 west)
echo "  after toggle: slot4=$s_west_after enabled=$west_after arm=$west_arm_after"
if [ "$SELFTEST" = connector-screen ]; then
    fail "SELFTEST: after the west-slot click the connector screen slot shows $s_west_after with west enabled=$west_after, so the check is alive"
fi
[ "$s_west_after" = "$want_after" ] || fail "the connector menu did not redraw after the toggle (slot4=$s_west_after, expected $want_after)"
[ "$west_after" != "$west_before" ] || fail "the west side did not toggle (still $west_after)"
[ "$west_arm_after" = "$west_after" ] || fail "the west arm ($west_arm_after) does not follow the mask ($west_after)"
expect_info 1 100 0 "$want_after_state"
ctl screenshot "${SHOT_DIR:-$(dirname "$SOCK")}/xnet-connectorscreen.png" >/dev/null
echo "  screenshot: ${SHOT_DIR:-$(dirname "$SOCK")}/xnet-connectorscreen.png"
ctl click-slot "$west_slot" >/dev/null
ctl wait 15
west_restored=$(connector_side 1 0 west)
echo "  after toggle-back: west=$west_restored"
[ "$west_restored" = "$west_before" ] || fail "the toggle-back did not restore west=$west_before (got $west_restored)"
ctl close >/dev/null
ctl wait 5

echo "== BA: the controller screen's channel toggle (screentoggle) =="
# The A fixture (controller 1,100,1; channel 0 item, west extract /
# east insert). Upstream's GuiController draws a TAG_ENABLED toggle per
# channel beside its type button; the reduced screen carries both on the
# channel's one slot: a left click cycles the kind (AD), a right click
# flips the channel's own switch. A disabled channel keeps its entries
# and moves nothing over 100 ticks; a second right click turns it back on
# and stone moves again.
say "xnet channel 1 100 1 0 enabled on"
ctl wait 3 >/dev/null
refill 0 100 0 8
ctl command "execute in minecraft:the_end run tp @s 1.5 101 1.5" >/dev/null
ctl wait 10
ctl look-at block 1 100 1 >/dev/null
ctl wait 5
ctl interact 1 100 1 >/dev/null
ctl wait 15
screen_json=$(ctl screen)
case "$screen_json" in *"XNet Controller"*) ;; *) fail "the controller screen did not open at the A fixture (screen: $screen_json)" ;; esac
ch0_slot=$(ctl screen | jq -r '[.slots[] | select(.slot >= 300)] | sort_by(.slot)[0].slot // -1')
[ "$ch0_slot" != "-1" ] || fail "no channel-0 slot to click in the controller screen"
ctl click-slot "$ch0_slot" right
ctl wait 15
expect_info 1 100 1 ", disabled"
ctl screenshot "${SHOT_DIR:-$(dirname "$SOCK")}/xnet-screentoggle.png" >/dev/null
echo "  screenshot: ${SHOT_DIR:-$(dirname "$SOCK")}/xnet-screentoggle.png"
toggle_line=$(ctl messages 12 | jq -r '.chat[]' | grep "at 1,100,1: channel 0 item" | head -1)
echo "  channel after the right click: $toggle_line"
case "$toggle_line" in *", disabled"*) ;; *) fail "the channel did not read disabled after the right click: $toggle_line" ;; esac
if [ "$SELFTEST" = screentoggle ]; then
    fail "SELFTEST: after the right click the channel readback is '$toggle_line', so the check is alive"
fi
sink_before=$(count 5 100 0 minecraft:stone)
source_before=$(count 0 100 0 minecraft:stone)
ctl wait 100
sink_after=$(count 5 100 0 minecraft:stone)
source_after=$(count 0 100 0 minecraft:stone)
echo "  disabled over 100 ticks: destination +$(( sink_after - sink_before )), source $source_before -> $source_after"
[ "$sink_after" = "$sink_before" ] || fail "the disabled channel moved $(( sink_after - sink_before )) stone"
[ "$source_after" = "$source_before" ] || fail "the disabled channel took $(( source_before - source_after )) stone from the source"
# Top the buffer up while the channel is off (no tick cost can move it) so
# the second click has power to move stone again; the exact amount stored is
# the buffer's own room, so the reply is echoed rather than pinned.
read -r held _ _ <<< "$(snap_energy 1 100 1)"
charge=$(( 100000 - held < 4000 ? 100000 - held : 4000 ))
if [ "$charge" -gt 0 ]; then
    say "xnet charge 1 100 1 $charge"
    ctl wait 3 >/dev/null
fi
read -r held_after _ _ <<< "$(snap_energy 1 100 1)"
echo "  controller buffer before the re-enable: $held -> $held_after FE"
[ "$held_after" -ge 1000 ] || fail "the controller holds only $held_after FE, too little for the re-enabled channel"
# Reopen the screen before the second click: the first right click leaves the
# client's predicted cursor stack behind, and a fresh menu is the state a
# player toggling twice actually sees (the toggle in the channel editor).
ctl close >/dev/null
ctl wait 5
refill 0 100 0 8
ctl interact 1 100 1 >/dev/null
ctl wait 15
ch0_slot=$(ctl screen | jq -r '[.slots[] | select(.slot >= 300)] | sort_by(.slot)[0].slot // -1')
[ "$ch0_slot" != "-1" ] || fail "no channel-0 slot to click in the reopened controller screen"
ctl click-slot "$ch0_slot" right
ctl wait 15
expect_info 1 100 1 "channel 0 item"
toggle_line=$(ctl messages 12 | jq -r '.chat[]' | grep "at 1,100,1: channel 0 item" | head -1)
echo "  channel after the second right click: $toggle_line"
case "$toggle_line" in *", disabled"*) fail "the channel is still disabled after the second right click: $toggle_line" ;; esac
before=$(count 5 100 0 minecraft:stone)
for _ in $(seq 1 60); do
    [ "$(count 5 100 0 minecraft:stone)" -ge $(( before + 4 )) ] && break
    ctl wait 20 >/dev/null
done
after=$(count 5 100 0 minecraft:stone)
echo "  re-enabled: destination +$(( after - before )) (expected at least 4)"
[ "$after" -ge $(( before + 4 )) ] || fail "the re-enabled channel moved only $(( after - before )) stone"
ctl close >/dev/null
ctl wait 5

echo "== BB: the controller screen's distribution-mode switch (screenmode) =="
# The A fixture (controller 1,100,1; channel 0 item, west extract / east
# insert) plus a second inserter on the cable at 3,100,0: the connector
# (3,100,1) serves the chest above it (3,100,2) through its south side.
# Upstream's channel editor offers the distribution mode in its settings
# panel; the reduced screen carries it on the channel's one slot: a shift
# click (ClickType QUICK_MOVE, mode 1) flips PRIORITY/ROUNDROBIN through the
# same saved channel `/xnet mode` edits. Round robin feeds both sinks in one
# window; priority fills one.
say "xnet channel 1 100 1 0 enabled on"
ctl wait 3 >/dev/null
block_at 3 1 xnet:connector
block_at 3 2 minecraft:chest
ctl wait 8
say "xnet connector 1 100 1 0 3 100 1 south ins"
ctl wait 3 >/dev/null
say "xnet mode 1 100 1 0 priority"
ctl wait 3 >/dev/null
expect_info 1 100 1 "channel 0 item, 3 connector(s), priority"
# Top the buffer up: each window below needs its tick cost.
read -r held _ _ <<< "$(snap_energy 1 100 1)"
charge=$(( 100000 - held < 40000 ? 100000 - held : 40000 ))
if [ "$charge" -gt 0 ]; then
    say "xnet charge 1 100 1 $charge"
    ctl wait 3 >/dev/null
fi
ctl command "execute in minecraft:the_end run tp @s 1.5 101 1.5" >/dev/null
ctl wait 10
ctl look-at block 1 100 1 >/dev/null
ctl wait 5
ctl interact 1 100 1 >/dev/null
ctl wait 15
screen_json=$(ctl screen)
case "$screen_json" in *"XNet Controller"*) ;; *) fail "the controller screen did not open at the A fixture (screen: $screen_json)" ;; esac
ch0_slot=$(ctl screen | jq -r '[.slots[] | select(.slot >= 300)] | sort_by(.slot)[0].slot // -1')
[ "$ch0_slot" != "-1" ] || fail "no channel-0 slot to click in the controller screen"
ctl click-slot "$ch0_slot" shift
ctl wait 15
expect_info 1 100 1 "channel 0 item, 3 connector(s), roundrobin"
mode_line=$(ctl messages 12 | jq -r '.chat[]' | grep "at 1,100,1: channel 0 item" | head -1)
echo "  channel after the shift click: $mode_line"
ctl screenshot "${SHOT_DIR:-$(dirname "$SOCK")}/xnet-screenmode.png" >/dev/null
echo "  screenshot: ${SHOT_DIR:-$(dirname "$SOCK")}/xnet-screenmode.png"
if [ "$SELFTEST" = screenmode ]; then
    fail "SELFTEST: after the shift click the channel readback is '$mode_line', so the check is alive"
fi
ctl close >/dev/null
ctl wait 5
# Round robin, in one window: both inserters get a share.
fresh_chest 5 0
fresh_chest 3 2
refill 0 100 0 20
east_before=$(count 5 100 0 minecraft:stone)
south_before=$(count 3 100 2 minecraft:stone)
ctl wait 200
east=$(( $(count 5 100 0 minecraft:stone) - east_before ))
south=$(( $(count 3 100 2 minecraft:stone) - south_before ))
echo "  round robin window: east +$east, south +$south"
[ "$east" -ge 5 ] || fail "round robin never used the east inserter ($east)"
[ "$south" -ge 5 ] || fail "round robin never used the south inserter ($south)"
[ $(( east + south )) -ge 14 ] || fail "round robin lost items (east $east, south $south)"
# Second shift click: back to priority, which fills one inserter only.
ctl interact 1 100 1 >/dev/null
ctl wait 15
ch0_slot=$(ctl screen | jq -r '[.slots[] | select(.slot >= 300)] | sort_by(.slot)[0].slot // -1')
[ "$ch0_slot" != "-1" ] || fail "no channel-0 slot to click in the reopened controller screen"
ctl click-slot "$ch0_slot" shift
ctl wait 15
expect_info 1 100 1 "channel 0 item, 3 connector(s), priority"
mode_line=$(ctl messages 12 | jq -r '.chat[]' | grep "at 1,100,1: channel 0 item" | head -1)
echo "  channel after the second shift click: $mode_line"
ctl close >/dev/null
ctl wait 5
fresh_chest 5 0
fresh_chest 3 2
refill 0 100 0 20
east_before=$(count 5 100 0 minecraft:stone)
south_before=$(count 3 100 2 minecraft:stone)
ctl wait 200
east=$(( $(count 5 100 0 minecraft:stone) - east_before ))
south=$(( $(count 3 100 2 minecraft:stone) - south_before ))
echo "  priority window: east +$east, south +$south"
[ $(( east + south )) -ge 14 ] || fail "priority lost items (east $east, south $south)"
[ "$east" = 0 ] || [ "$south" = 0 ] || fail "priority used both inserters (east $east, south $south)"

echo "== BC: the controller screen's filter ghost slots (screenfilter) =="
# The A fixture (controller 1,100,1; channel 0 item). Upstream's item
# connector editor draws an 18-slot ghost filter grid per connector side
# (`ItemConnectorSettings.FILTER_SIZE`); the reduced controller menu carries
# one filter slot per channel in its second row (menu slot 9+channel). A
# click with an item on the cursor or in the main hand writes that item on
# every item side of the channel, a click without one (or a right click)
# empties them. Filtered, the channel moves nothing while the source keeps
# its stone; cleared, it moves again.
say "xnet channel 1 100 1 0 enabled on"
ctl wait 3 >/dev/null
say "xnet speed 1 100 1 0 1 100 0 west 10"
ctl wait 3 >/dev/null
expect_info 1 100 1 "1,100,0 west extract, 1 item every 10 ticks"
# The ghost slot's source is the held item: a carried stack cannot reach
# this menu, because closing the inventory returns it to the inventory
# (measured in the first green attempt, run 50631383669).
ctl command "item replace entity @s hotbar.0 with minecraft:dirt" >/dev/null
ctl select 1 >/dev/null
ctl wait 3
ctl command "execute in minecraft:the_end run tp @s 1.5 101 1.5" >/dev/null
ctl wait 10
ctl look-at block 1 100 1 >/dev/null
ctl wait 5
ctl interact 1 100 1 >/dev/null
ctl wait 15
screen_json=$(ctl screen)
case "$screen_json" in *"XNet Controller"*) ;; *) fail "the controller screen did not open at the A fixture (screen: $screen_json)" ;; esac
filter_slot=$(ctl screen | jq -r '[.slots[] | select(.slot >= 300)] | sort_by(.slot)[9].slot // -1')
[ "$filter_slot" != "-1" ] || fail "no channel-0 filter slot in the controller screen"
ctl click-slot "$filter_slot" >/dev/null
ctl wait 15
expect_info 1 100 1 "filter minecraft:dirt"
filter_item=$(slot_item 9)
echo "  filter slot after the click: $filter_item"
[ "$filter_item" = "minecraft:dirt" ] || fail "the channel-0 filter slot shows $filter_item after the click"
ctl screenshot "${SHOT_DIR:-$(dirname "$SOCK")}/xnet-screenfilter.png" >/dev/null
echo "  screenshot: ${SHOT_DIR:-$(dirname "$SOCK")}/xnet-screenfilter.png"
# The blocked window: keep the buffer charged so the channel really ticks,
# then prove it moves nothing and takes nothing from the source.
read -r held _ _ <<< "$(snap_energy 1 100 1)"
charge=$(( 100000 - held < 4000 ? 100000 - held : 4000 ))
if [ "$charge" -gt 0 ]; then
    say "xnet charge 1 100 1 $charge"
    ctl wait 3 >/dev/null
fi
refill 0 100 0 8
src_before=$(count 0 100 0 minecraft:stone)
sink_before=$(( $(count 5 100 0 minecraft:stone) + $(count 3 100 2 minecraft:stone) ))
ctl wait 100
moved=$(( $(count 5 100 0 minecraft:stone) + $(count 3 100 2 minecraft:stone) - sink_before ))
kept=$(( $(count 0 100 0 minecraft:stone) - src_before ))
echo "  filtered window: destination +$moved, source +$kept"
[ "$moved" = 0 ] || fail "the filtered channel moved $moved stone"
[ "$kept" = 0 ] || fail "the filtered channel took $(( - kept )) stone from the source"
if [ "$SELFTEST" = screenfilter ]; then
    [ "$moved" != 0 ] || fail "SELFTEST: the filtered channel moved $moved stone over the window, so the check is alive"
fi
# The right click clears the filter, and the channel moves again.
ctl click-slot "$filter_slot" right >/dev/null
ctl wait 15
filter_item=$(slot_item 9)
echo "  filter slot after the right click: $filter_item"
[ "$filter_item" = "none" ] || fail "the channel-0 filter slot still shows $filter_item after the right click"
read -r held _ _ <<< "$(snap_energy 1 100 1)"
charge=$(( 100000 - held < 4000 ? 100000 - held : 4000 ))
if [ "$charge" -gt 0 ]; then
    say "xnet charge 1 100 1 $charge"
    ctl wait 3 >/dev/null
fi
before=$(( $(count 5 100 0 minecraft:stone) + $(count 3 100 2 minecraft:stone) ))
for _ in $(seq 1 60); do
    [ $(( $(count 5 100 0 minecraft:stone) + $(count 3 100 2 minecraft:stone) )) -ge $(( before + 4 )) ] && break
    ctl wait 20 >/dev/null
done
after=$(( $(count 5 100 0 minecraft:stone) + $(count 3 100 2 minecraft:stone) ))
echo "  cleared: destinations +$(( after - before )) (expected at least 4)"
[ "$after" -ge $(( before + 4 )) ] || fail "the cleared channel moved only $(( after - before )) stone"
ctl close >/dev/null
ctl wait 5
ctl command "item replace entity @s hotbar.0 with minecraft:air" >/dev/null
ctl wait 3

echo "== BD: the controller screen's channel copy/paste (screenpaste) =="
# The A fixture (controller 1,100,1; channel 0 item with three connector
# sides). Upstream's channel editor has a copy button on a used channel and a
# paste button on an unused one (GuiController.refreshChannelEditor); the
# reduced screen carries both on the channel's one slot as a shift-right
# click (ClickType QUICK_MOVE, mode 1, button 1). Channel 1 is unused, so it
# takes the paste: the whole saved channel - kind, mode, name and entries -
# is written over it and starts disabled, as upstream's pasteChannel sets it
# (`chan.setEnabled(false)`), and /xnet info reads it back with channel 0's
# kind and connector lines.
say "xnet channel 1 100 1 0 item"
ctl wait 3 >/dev/null
say "xnet channel 1 100 1 0 enabled on"
ctl wait 3 >/dev/null
say "xnet channel 1 100 1 1 none"
ctl wait 3 >/dev/null
expect_info 1 100 1 "channel 0 item"
ctl command "execute in minecraft:the_end run tp @s 1.5 101 1.5" >/dev/null
ctl wait 10
ctl look-at block 1 100 1 >/dev/null
ctl wait 5
ctl interact 1 100 1 >/dev/null
ctl wait 15
screen_json=$(ctl screen)
case "$screen_json" in *"XNet Controller"*) ;; *) fail "the controller screen did not open at the A fixture (screen: $screen_json)" ;; esac
ch0_slot=$(ctl screen | jq -r '[.slots[] | select(.slot >= 300)] | sort_by(.slot)[0].slot // -1')
ch1_slot=$(ctl screen | jq -r '[.slots[] | select(.slot >= 300)] | sort_by(.slot)[1].slot // -1')
[ "$ch0_slot" != "-1" ] || fail "no channel-0 slot to click in the controller screen"
[ "$ch1_slot" != "-1" ] || fail "no channel-1 slot to click in the controller screen"
ctl click-slot "$ch0_slot" right shift >/dev/null
ctl wait 15
ctl click-slot "$ch1_slot" right shift >/dev/null
ctl wait 15
ch1_item=$(slot_item 1)
echo "  channel 1 slot after the paste: $ch1_item"
[ "$ch1_item" = "xnet:connector_blue" ] || fail "channel 1's menu slot shows $ch1_item after the paste"
say "xnet info 1 100 1"
ctl wait 3 >/dev/null
# One snapshot for every assertion: two reads would see different windows as
# the controller keeps talking, and keep only the newest info block. The
# messages reply is newest first, so everything before the block's own
# network line is exactly that block (each /xnet info output starts with it).
# Each read is guarded: a transient ctl or jq failure must reach the
# assertions below as an empty read, not kill the script under `set -e` with
# nothing printed.
info_snapshot=$(ctl messages 30 2>/dev/null | jq -r '.chat[]' 2>/dev/null | awk '/at 1,100,1: network /{exit} {print}') || true
echo "  info snapshot: $(printf '%s\n' "$info_snapshot" | grep -c "at 1,100,1:") line(s) for the controller"
ch1_summary=$(printf '%s\n' "$info_snapshot" | grep "at 1,100,1: channel 1 " | grep "connector(s)" | head -1) || true
echo "  channel 1 summary: $ch1_summary"
case "$ch1_summary" in *"channel 1 item, 3 connector(s)"*) ;; *) fail "channel 1 did not read back as an item channel with three sides: $ch1_summary" ;; esac
case "$ch1_summary" in *", disabled"*) ;; *) fail "the pasted channel did not start disabled: $ch1_summary" ;; esac
ch0_entries=$(printf '%s\n' "$info_snapshot" | grep "at 1,100,1: channel 0 " | grep -v "connector(s)" | sed 's/.*channel 0 //' | sort) || true
ch1_entries=$(printf '%s\n' "$info_snapshot" | grep "at 1,100,1: channel 1 " | grep -v "connector(s)" | sed 's/.*channel 1 //' | sort) || true
echo "  channel 0 entry lines: $ch0_entries"
echo "  channel 1 entry lines: $ch1_entries"
[ -n "$ch0_entries" ] || fail "channel 0 has no connector lines to copy"
[ "$ch1_entries" = "$ch0_entries" ] || fail "channel 1's pasted connector lines differ from channel 0's: '$ch1_entries' vs '$ch0_entries'"
ctl screenshot "${SHOT_DIR:-$(dirname "$SOCK")}/xnet-screenpaste.png" >/dev/null
echo "  screenshot: ${SHOT_DIR:-$(dirname "$SOCK")}/xnet-screenpaste.png"
if [ "$SELFTEST" = screenpaste ]; then
    [ "$ch1_entries" != "$ch0_entries" ] || fail "SELFTEST: channel 1 pasted channel 0's connector lines exactly ('$ch1_entries'), so the check is alive"
fi
ctl close >/dev/null
ctl wait 5

echo "== BE: the controller screen's channel remove button (screenremove) =="
# The A fixture (controller 1,100,1; channel 0 item with three connector
# sides). Upstream's channel editor draws an "x" beside a used channel
# (GuiController.refreshChannelEditor:364-368); the reduced screen carries it
# on the channel's one slot as the middle click (button 2; a slot middle click
# is the creative pick-block, so it arrives as mode 3 CLONE, not mode 0
# PICKUP - the one gesture no earlier slice used). TileEntityController.removeChannel writes
# ChannelInfo.EMPTY back over it: the channel reads none, its entries are gone,
# and nothing moves any more.
say "xnet channel 1 100 1 0 item"
ctl wait 3 >/dev/null
say "xnet channel 1 100 1 0 enabled on"
ctl wait 3 >/dev/null
say "xnet connector 1 100 1 0 1 100 0 west ext"
ctl wait 2 >/dev/null
say "xnet connector 1 100 1 0 4 100 0 east ins"
ctl wait 2 >/dev/null
say "xnet connector 1 100 1 0 3 100 1 south ins"
ctl wait 3 >/dev/null
expect_info 1 100 1 "channel 0 item, 3 connector(s)"
read -r held _ _ <<< "$(snap_energy 1 100 1)"
charge=$(( 100000 - held < 4000 ? 100000 - held : 4000 ))
if [ "$charge" -gt 0 ]; then
    say "xnet charge 1 100 1 $charge"
    ctl wait 3 >/dev/null
fi
refill 0 100 0 8
ctl command "execute in minecraft:the_end run tp @s 1.5 101 1.5" >/dev/null
ctl wait 10
ctl look-at block 1 100 1 >/dev/null
ctl wait 5
ctl interact 1 100 1 >/dev/null
ctl wait 15
screen_json=$(ctl screen)
case "$screen_json" in *"XNet Controller"*) ;; *) fail "the controller screen did not open at the A fixture (screen: $screen_json)" ;; esac
ch0_slot=$(ctl screen | jq -r '[.slots[] | select(.slot >= 300)] | sort_by(.slot)[0].slot // -1')
[ "$ch0_slot" != "-1" ] || fail "no channel-0 slot to click in the controller screen"
ctl ui | jq -e --arg id "slot-$ch0_slot" '.widgets[] | select(.id == $id)' >/dev/null \
    || fail "the channel-0 slot is not a clickable widget (id slot-$ch0_slot)"
ctl click "slot-$ch0_slot" middle >/dev/null
ctl wait 15
# One snapshot for every assertion: the newest /xnet info block, its network
# line included (the enabled count is on it), is everything up to and
# including the first network line (messages are newest first), and every read
# is guarded so a transient failure reaches the assertions as an empty read
# instead of killing the script.
say "xnet info 1 100 1"
ctl wait 3 >/dev/null
info_snapshot=$(ctl messages 30 2>/dev/null | jq -r '.chat[]' 2>/dev/null | awk '{print} /at 1,100,1: network /{exit}') || true
enabled_line=$(printf '%s\n' "$info_snapshot" | grep "at 1,100,1: network " | head -1) || true
ch0_lines=$(printf '%s\n' "$info_snapshot" | grep "at 1,100,1: channel 0 " || true)
echo "  controller after the middle click: $enabled_line"
echo "  channel 0 lines after the remove: ${ch0_lines:-none}"
case "$enabled_line" in *"0 channel(s) enabled"*) ;; *) fail "the controller still has an enabled channel after the remove: $enabled_line" ;; esac
[ -z "$ch0_lines" ] || fail "channel 0 still lists after the remove: $ch0_lines"
ctl screenshot "${SHOT_DIR:-$(dirname "$SOCK")}/xnet-screenremove.png" >/dev/null
echo "  screenshot: ${SHOT_DIR:-$(dirname "$SOCK")}/xnet-screenremove.png"
sink_before=$(( $(count 5 100 0 minecraft:stone) + $(count 3 100 2 minecraft:stone) ))
source_before=$(count 0 100 0 minecraft:stone)
ctl wait 100
sink_after=$(( $(count 5 100 0 minecraft:stone) + $(count 3 100 2 minecraft:stone) ))
source_after=$(count 0 100 0 minecraft:stone)
echo "  removed over 100 ticks: destination +$(( sink_after - sink_before )), source $source_before -> $source_after"
[ "$sink_after" = "$sink_before" ] || fail "the removed channel moved $(( sink_after - sink_before )) stone"
[ "$source_after" = "$source_before" ] || fail "the removed channel took $(( source_before - source_after )) stone from the source"
if [ "$SELFTEST" = screenremove ]; then
    [ -n "$ch0_lines" ] || fail "SELFTEST: channel 0 lists no connector lines after the middle click, so the check is alive"
fi
ctl close >/dev/null
ctl wait 5
# Cycle the removed channel back to item with a left click: it must start as a
# fresh channel, not as the removed one with its entries resurrected from the
# merged save (the channel keys are merged into the block entity). Channel 0's
# menu slot is the container's slot 0 (300 in ctl numbering) and it is empty
# now, so it is clicked by number, not from the screen's non-empty list.
ctl interact 1 100 1 >/dev/null
ctl wait 15
ctl click-slot 300
ctl wait 15
expect_info 1 100 1 "channel 0 item, 0 connector(s)"
ctl close >/dev/null
ctl wait 5
# Restore the A fixture for the phases after this one.
say "xnet connector 1 100 1 0 1 100 0 west ext"
ctl wait 2 >/dev/null
say "xnet connector 1 100 1 0 4 100 0 east ins"
ctl wait 2 >/dev/null
say "xnet connector 1 100 1 0 3 100 1 south ins"
ctl wait 2 >/dev/null
say "xnet channel 1 100 1 0 enabled on"
ctl wait 3 >/dev/null
expect_info 1 100 1 "channel 0 item, 3 connector(s)"

echo "== BF: the controller screen's indexed filter ghost slots (screenindex) =="
# The A fixture (controller 1,100,1; channel 0 item with three connector
# sides). Upstream's controller container carries four filter-module slots
# (`TileEntityController.FILTER_SLOTS`, the FLT cards) whose caches
# `getIndexedFilter` answers to an entry's `filterIndex`; the reduced screen
# carries them as four ghost slots on the menu's third row (18..21), since
# eight channels, eight filter slots and four indexed ones need three rows.
# A click with an item on the cursor or in the main hand writes that item
# into the slot's indexed filter, a right click empties it (the same rule as
# `/xnet indexfilter`), and an entry naming the slot matches only what it
# holds.
say "xnet speed 1 100 1 0 1 100 0 west 10"
say "xnet stack 1 100 1 0 1 100 0 west single"
say "xnet amount 1 100 1 0 1 100 0 west 1"
say "xnet count 1 100 1 0 1 100 0 west -"
say "xnet extractmode 1 100 1 0 1 100 0 west first"
say "xnet blacklist 1 100 1 0 1 100 0 west off"
say "xnet redstone 1 100 1 0 1 100 0 west ignored"
say "xnet filtermode 1 100 1 0 1 100 0 west tags off"
say "xnet filtermode 1 100 1 0 1 100 0 west meta off"
say "xnet filtermode 1 100 1 0 1 100 0 west nbt off"
say "xnet filter 1 100 1 0 1 100 0 west -"
say "xnet filterindex 1 100 1 0 1 100 0 west -"
for bf_i in 1 2 3 4; do say "xnet indexfilter 1 100 1 $bf_i -"; done
ctl wait 4 >/dev/null
read -r bf_held _ _ <<< "$(snap_energy 1 100 1)"
if [ "${bf_held:-0}" = 0 ]; then charge_xnet 1 100 1 100000; fi
# The entry names indexed slot 1 (the menu's first indexed slot).
say "xnet filterindex 1 100 1 0 1 100 0 west 1"
ctl wait 3 >/dev/null
expect_info 1 100 1 "filter all, idx 1"
fresh_chest 5 0
fresh_chest 3 2
refill 0 100 0 16
# Put stone in indexed slot 0 through the screen's ghost slot: the source is
# the held item (a carried stack cannot reach this menu, as BC measured).
ctl command "item replace entity @s hotbar.0 with minecraft:stone" >/dev/null
ctl select 1 >/dev/null
ctl wait 3
ctl command "execute in minecraft:the_end run tp @s 1.5 101 1.5" >/dev/null
ctl wait 10
ctl look-at block 1 100 1 >/dev/null
ctl wait 5
ctl interact 1 100 1 >/dev/null
ctl wait 15
screen_json=$(ctl screen)
case "$screen_json" in *"XNet Controller"*) ;; *) fail "the controller screen did not open at the A fixture (screen: $screen_json)" ;; esac
index_slot=$(ctl screen | jq -r '[.slots[] | select(.slot >= 300)] | sort_by(.slot)[18].slot // -1')
[ "$index_slot" != "-1" ] || fail "no indexed-filter slot in the controller screen"
ctl click-slot "$index_slot" >/dev/null
ctl wait 15
index_item=$(slot_item 18)
echo "  indexed slot after the stone click: $index_item"
[ "$index_item" = "minecraft:stone" ] || fail "the indexed slot shows $index_item after the stone click"
expect_info 1 100 1 "indexed filter 1: minecraft:stone"
if [ "$SELFTEST" = screenindex ]; then
    [ "$index_item" != "minecraft:stone" ] || fail "SELFTEST: the indexed slot reads $index_item after the click, so the check is alive"
fi
# The entry matches through the slot: the destination fills while the
# source drains.
sink_before=$(( $(count 5 100 0 minecraft:stone) + $(count 3 100 2 minecraft:stone) ))
source_before=$(count 0 100 0 minecraft:stone)
ctl wait 100
sink_after=$(( $(count 5 100 0 minecraft:stone) + $(count 3 100 2 minecraft:stone) ))
source_after=$(count 0 100 0 minecraft:stone)
echo "  stone in slot 0: destination +$(( sink_after - sink_before )), source $source_before -> $source_after"
[ $(( sink_after - sink_before )) -ge 3 ] || fail "the indexed screen filter moved $(( sink_after - sink_before )) stone"
[ "$source_after" -lt "$source_before" ] || fail "the source did not drain while the indexed screen filter matched"
ctl screenshot "${SHOT_DIR:-$(dirname "$SOCK")}/xnet-screenindex.png" >/dev/null
echo "  screenshot: ${SHOT_DIR:-$(dirname "$SOCK")}/xnet-screenindex.png"
# The right click clears the slot; closing and reopening empties the cursor, so
# the next click's source is the held dirt, not a stack the clear returned.
ctl click-slot "$index_slot" right >/dev/null
ctl wait 15
index_item=$(slot_item 18)
echo "  indexed slot after the right click: $index_item"
[ "$index_item" = "none" ] || fail "the indexed slot shows $index_item after the right click"
ctl close >/dev/null
ctl wait 5
ctl command "item replace entity @s hotbar.0 with minecraft:dirt" >/dev/null
ctl select 1 >/dev/null
ctl wait 3
ctl interact 1 100 1 >/dev/null
ctl wait 15
index_slot=$(ctl screen | jq -r '[.slots[] | select(.slot >= 300)] | sort_by(.slot)[18].slot // -1')
ctl click-slot "$index_slot" >/dev/null
ctl wait 15
index_item=$(slot_item 18)
echo "  indexed slot after the dirt click: $index_item"
[ "$index_item" = "minecraft:dirt" ] || fail "the indexed slot shows $index_item after the dirt click"
expect_info 1 100 1 "indexed filter 1: minecraft:dirt"
sink_before=$(( $(count 5 100 0 minecraft:stone) + $(count 3 100 2 minecraft:stone) ))
source_before=$(count 0 100 0 minecraft:stone)
ctl wait 100
sink_after=$(( $(count 5 100 0 minecraft:stone) + $(count 3 100 2 minecraft:stone) ))
source_after=$(count 0 100 0 minecraft:stone)
echo "  dirt in slot 0: destination +$(( sink_after - sink_before )), source $source_before -> $source_after"
[ "$sink_after" = "$sink_before" ] || fail "the dirt-indexed channel moved $(( sink_after - sink_before )) stone"
[ "$source_after" = "$source_before" ] || fail "the dirt-indexed channel took $(( source_before - source_after )) stone from the source"
# Clear up: the slot and the entry's index, so the phases after BF start clean.
ctl click-slot "$index_slot" right >/dev/null
ctl wait 10
say "xnet filterindex 1 100 1 0 1 100 0 west -"
ctl wait 3 >/dev/null
ctl close >/dev/null
ctl wait 5
ctl command "item replace entity @s hotbar.0 with minecraft:air" >/dev/null
ctl wait 3

echo "== BG: the controller screen's entry index cycle (screenentryindex) =="
# The A fixture (controller 1,100,1; channel 0 item with three connector
# sides). Upstream's item connector editor draws its filterIndex choice
# (Off/1/2/3/4) beside the filter grid (`ItemConnectorSettings.createGui`,
# a ChoiceLabel advancing one choice per click and wrapping); the reduced
# screen carries it on the shift click of the channel's filter ghost slot,
# forwarding the click to every item side's widget, so an entry can name one
# of the controller's four indexed filters without /xnet filterindex.
say "xnet speed 1 100 1 0 1 100 0 west 10"
say "xnet stack 1 100 1 0 1 100 0 west single"
say "xnet amount 1 100 1 0 1 100 0 west 1"
say "xnet count 1 100 1 0 1 100 0 west -"
say "xnet extractmode 1 100 1 0 1 100 0 west first"
say "xnet blacklist 1 100 1 0 1 100 0 west off"
say "xnet redstone 1 100 1 0 1 100 0 west ignored"
say "xnet filtermode 1 100 1 0 1 100 0 west tags off"
say "xnet filtermode 1 100 1 0 1 100 0 west meta off"
say "xnet filtermode 1 100 1 0 1 100 0 west nbt off"
say "xnet filter 1 100 1 0 1 100 0 west -"
for bg_pair in "west:1 100 0" "east:4 100 0" "south:3 100 1"; do
    say "xnet filterindex 1 100 1 0 ${bg_pair#*:} ${bg_pair%%:*} -"
done
for bg_i in 1 2 3 4; do say "xnet indexfilter 1 100 1 $bg_i -"; done
ctl wait 4 >/dev/null
read -r bg_held _ _ <<< "$(snap_energy 1 100 1)"
if [ "${bg_held:-0}" = 0 ]; then charge_xnet 1 100 1 100000; fi
# The two indexed slots the entries will name, by command (their screen
# clicks were proved in BF).
say "xnet indexfilter 1 100 1 1 minecraft:stone"
say "xnet indexfilter 1 100 1 2 minecraft:dirt"
ctl wait 3 >/dev/null
fresh_chest 0 0
fresh_chest 5 0
fresh_chest 3 2
ctl wait 2 >/dev/null
ctl container 0 100 0 minecraft:stone 16 >/dev/null
ctl container 0 100 0 minecraft:dirt 16 >/dev/null
ctl wait 2 >/dev/null
# Open the controller screen and shift-click channel 0's filter ghost slot
# (menu slot 9, the second row's first): one click moves every entry from
# Off to 1.
ctl command "execute in minecraft:the_end run tp @s 1.5 101 1.5" >/dev/null
ctl wait 10
ctl look-at block 1 100 1 >/dev/null
ctl wait 5
ctl interact 1 100 1 >/dev/null
ctl wait 15
screen_json=$(ctl screen)
case "$screen_json" in *"XNet Controller"*) ;; *) fail "the controller screen did not open at the A fixture (screen: $screen_json)" ;; esac
filter_slot=$(ctl screen | jq -r '[.slots[] | select(.slot >= 300)] | sort_by(.slot)[9].slot // -1')
[ "$filter_slot" != "-1" ] || fail "no channel-0 filter slot in the controller screen"
ctl ui | jq -e --arg id "slot-$filter_slot" '.widgets[] | select(.id == $id)' >/dev/null \
    || fail "the channel-0 filter slot is not a clickable widget (id slot-$filter_slot)"
ctl click "slot-$filter_slot" shift >/dev/null
ctl wait 15
say "xnet info 1 100 1"
ctl wait 3 >/dev/null
bg_snapshot=$(ctl messages 60 2>/dev/null | jq -r '.chat[]' 2>/dev/null | awk '{print} /at 1,100,1: network /{exit}') || true
bg_lines=$(printf '%s\n' "$bg_snapshot" | grep "at 1,100,1: channel 0 " | grep -v "connector(s)" || true)
echo "  channel 0 entry lines after one shift click:"
printf '%s\n' "$bg_lines" | sed 's/^/    /'
[ -n "$bg_lines" ] || fail "channel 0 lists no entry lines after the shift click"
if printf '%s\n' "$bg_lines" | grep -q -v "idx 1"; then
    fail "not every channel-0 entry reads idx 1 after one shift click: $bg_lines"
fi
ctl close >/dev/null
ctl wait 5
# Index 1 names indexed slot 0 (stone): the stone drains and the dirt stays.
bg_sink_before=$(( $(count 5 100 0 minecraft:stone) + $(count 3 100 2 minecraft:stone) ))
bg_source_before=$(count 0 100 0 minecraft:stone)
ctl wait 100
bg_sink_after=$(( $(count 5 100 0 minecraft:stone) + $(count 3 100 2 minecraft:stone) ))
bg_source_after=$(count 0 100 0 minecraft:stone)
echo "  idx 1 (indexed slot 0 stone): destination stone +$(( bg_sink_after - bg_sink_before )), source $bg_source_before -> $bg_source_after"
[ $(( bg_sink_after - bg_sink_before )) -ge 3 ] || fail "the idx-1 channel moved $(( bg_sink_after - bg_sink_before )) stone"
[ "$bg_source_after" -lt "$bg_source_before" ] || fail "the source did not drain with idx 1"
# A second shift click moves every entry to 2, naming indexed slot 1 (dirt).
ctl interact 1 100 1 >/dev/null
ctl wait 15
screen_json=$(ctl screen)
case "$screen_json" in *"XNet Controller"*) ;; *) fail "the controller screen did not open again (screen: $screen_json)" ;; esac
filter_slot=$(ctl screen | jq -r '[.slots[] | select(.slot >= 300)] | sort_by(.slot)[9].slot // -1')
ctl click "slot-$filter_slot" shift >/dev/null
ctl wait 15
say "xnet info 1 100 1"
ctl wait 3 >/dev/null
bg_snapshot=$(ctl messages 60 2>/dev/null | jq -r '.chat[]' 2>/dev/null | awk '{print} /at 1,100,1: network /{exit}') || true
bg_lines=$(printf '%s\n' "$bg_snapshot" | grep "at 1,100,1: channel 0 " | grep -v "connector(s)" || true)
echo "  channel 0 entry lines after the second shift click:"
printf '%s\n' "$bg_lines" | sed 's/^/    /'
if printf '%s\n' "$bg_lines" | grep -q -v "idx 2"; then
    fail "not every channel-0 entry reads idx 2 after the second shift click: $bg_lines"
fi
ctl screenshot "${SHOT_DIR:-$(dirname "$SOCK")}/xnet-screenentryindex.png" >/dev/null
echo "  screenshot: ${SHOT_DIR:-$(dirname "$SOCK")}/xnet-screenentryindex.png"
ctl close >/dev/null
# Settle first: an operation that was due under index 1 still runs for a few
# ticks after the click, so the baselines below are read after it.
ctl wait 20
# Re-seed the source with stone: the idx-1 window may have drained it, and an
# index that still matched stone would move it in the next window - the
# "stone stays" check must be able to fail.
ctl container 0 100 0 minecraft:stone 16 >/dev/null
ctl wait 2 >/dev/null
# Index 2 names indexed slot 1 (dirt): only dirt moves, the stone stays.
bg_sink_dirt_before=$(( $(count 5 100 0 minecraft:dirt) + $(count 3 100 2 minecraft:dirt) ))
bg_sink_stone_before=$(( $(count 5 100 0 minecraft:stone) + $(count 3 100 2 minecraft:stone) ))
bg_source_dirt_before=$(count 0 100 0 minecraft:dirt)
bg_source_stone_before=$(count 0 100 0 minecraft:stone)
ctl wait 100
bg_sink_dirt_after=$(( $(count 5 100 0 minecraft:dirt) + $(count 3 100 2 minecraft:dirt) ))
bg_sink_stone_after=$(( $(count 5 100 0 minecraft:stone) + $(count 3 100 2 minecraft:stone) ))
bg_source_dirt_after=$(count 0 100 0 minecraft:dirt)
bg_source_stone_after=$(count 0 100 0 minecraft:stone)
echo "  idx 2 (indexed slot 1 dirt): destination dirt +$(( bg_sink_dirt_after - bg_sink_dirt_before )), stone +$(( bg_sink_stone_after - bg_sink_stone_before )); source dirt $bg_source_dirt_before -> $bg_source_dirt_after, stone $bg_source_stone_before -> $bg_source_stone_after"
[ $(( bg_sink_dirt_after - bg_sink_dirt_before )) -ge 3 ] || fail "the idx-2 channel moved $(( bg_sink_dirt_after - bg_sink_dirt_before )) dirt"
[ "$bg_sink_stone_after" = "$bg_sink_stone_before" ] || fail "idx 2 moved stone to the destination (+$(( bg_sink_stone_after - bg_sink_stone_before )))"
[ "$bg_source_stone_after" = "$bg_source_stone_before" ] || fail "idx 2 took stone from the source ($bg_source_stone_before -> $bg_source_stone_after)"
[ "$bg_source_dirt_after" -lt "$bg_source_dirt_before" ] || fail "the source dirt did not drain with idx 2"
if [ "$SELFTEST" = screenentryindex ]; then
    printf '%s\n' "$bg_lines" | grep -q -v "idx 2" \
        || fail "SELFTEST: every channel-0 entry reads idx 2 after the second shift click, so the check is alive"
fi
# Clear up: the index on every side, the indexed slots and the source.
for bg_pair in "west:1 100 0" "east:4 100 0" "south:3 100 1"; do
    say "xnet filterindex 1 100 1 0 ${bg_pair#*:} ${bg_pair%%:*} -"
done
for bg_i in 1 2 3 4; do say "xnet indexfilter 1 100 1 $bg_i -"; done
ctl wait 3 >/dev/null
fresh_chest 0 0
ctl wait 2 >/dev/null

echo "== BH: the filter ghost slot's entry removal (screenfilterdrop) =="
# The west extractor filters stone then dirt: the ghost slot shows the first
# entry, and the other channel-0 sides start with no filter of their own.
for bh_pair in "west:1 100 0" "east:4 100 0" "south:3 100 1"; do
    say "xnet filter 1 100 1 0 ${bh_pair#*:} ${bh_pair%%:*} -"
done
say "xnet filter 1 100 1 0 1 100 0 west minecraft:stone"
say "xnet filter 1 100 1 0 1 100 0 west minecraft:dirt"
ctl wait 3 >/dev/null
fresh_chest 5 0
fresh_chest 3 2
ctl wait 2 >/dev/null
# Open the controller screen and read the filter slot: it shows stone.
ctl command "execute in minecraft:the_end run tp @s 1.5 101 1.5" >/dev/null
ctl wait 10
ctl look-at block 1 100 1 >/dev/null
ctl wait 5
ctl interact 1 100 1 >/dev/null
ctl wait 15
screen_json=$(ctl screen)
case "$screen_json" in *"XNet Controller"*) ;; *) fail "the controller screen did not open at the A fixture (screen: $screen_json)" ;; esac
filter_slot=$(ctl screen | jq -r '[.slots[] | select(.slot >= 300)] | sort_by(.slot)[9].slot // -1')
[ "$filter_slot" != "-1" ] || fail "no channel-0 filter slot in the controller screen"
ctl ui | jq -e --arg id "slot-$filter_slot" '.widgets[] | select(.id == $id)' >/dev/null \
    || fail "the channel-0 filter slot is not a clickable widget (id slot-$filter_slot)"
bh_before=$(slot_item 9)
echo "  filter slot before the drop: $bh_before"
[ "$bh_before" = "minecraft:stone" ] || fail "the filter slot shows $bh_before before the drop (expected minecraft:stone)"
# The shift-right click empties the shown slot: stone leaves every list.
ctl click "slot-$filter_slot" right shift >/dev/null
ctl wait 15
bh_after=$(slot_item 9)
echo "  filter slot after the shift-right click: $bh_after"
[ "$bh_after" = "minecraft:dirt" ] || fail "the filter slot shows $bh_after after the first drop (expected minecraft:dirt)"
ctl screenshot "${SHOT_DIR:-$(dirname "$SOCK")}/xnet-screenfilterdrop.png" >/dev/null
echo "  screenshot: ${SHOT_DIR:-$(dirname "$SOCK")}/xnet-screenfilterdrop.png"
if [ "$SELFTEST" = screenfilterdrop ]; then
    [ "$bh_after" != "minecraft:dirt" ] || fail "SELFTEST: the filter slot shows minecraft:dirt after the drop, so the check is alive (selftest: must fail)"
fi
ctl close >/dev/null
ctl wait 5
expect_info 1 100 1 "filter minecraft:dirt"
# Charge the controller so the channel really ticks in every window below.
bh_charge() {
    local held charge
    read -r held _ _ <<< "$(snap_energy 1 100 1)"
    charge=$(( 100000 - held < 4000 ? 100000 - held : 4000 ))
    if [ "$charge" -gt 0 ]; then
        say "xnet charge 1 100 1 $charge"
        ctl wait 3 >/dev/null
    fi
}
# Window 1a: only stone in the source - the dropped entry must not move it.
bh_charge
fresh_chest 0 0
ctl wait 2 >/dev/null
ctl container 0 100 0 minecraft:stone 16 >/dev/null
ctl wait 2 >/dev/null
bh_sink_before=$(( $(count 5 100 0 minecraft:stone) + $(count 3 100 2 minecraft:stone) ))
bh_source_before=$(count 0 100 0 minecraft:stone)
ctl wait 100
bh_sink_after=$(( $(count 5 100 0 minecraft:stone) + $(count 3 100 2 minecraft:stone) ))
bh_source_after=$(count 0 100 0 minecraft:stone)
echo "  after the first drop, stone only: destination +$(( bh_sink_after - bh_sink_before )), source $bh_source_before -> $bh_source_after"
[ "$bh_sink_after" = "$bh_sink_before" ] || fail "the dropped stone still reached the destination (+$(( bh_sink_after - bh_sink_before )))"
[ "$bh_source_after" = "$bh_source_before" ] || fail "the dropped stone still left the source ($bh_source_before -> $bh_source_after)"
# Window 1b: only dirt in the source - the remaining entry still moves it.
bh_charge
fresh_chest 0 0
ctl wait 2 >/dev/null
ctl container 0 100 0 minecraft:dirt 16 >/dev/null
ctl wait 2 >/dev/null
bh_dirt_before=$(( $(count 5 100 0 minecraft:dirt) + $(count 3 100 2 minecraft:dirt) ))
bh_dirt_src_before=$(count 0 100 0 minecraft:dirt)
ctl wait 100
bh_dirt_after=$(( $(count 5 100 0 minecraft:dirt) + $(count 3 100 2 minecraft:dirt) ))
bh_dirt_src_after=$(count 0 100 0 minecraft:dirt)
echo "  after the first drop, dirt only: destination +$(( bh_dirt_after - bh_dirt_before )), source $bh_dirt_src_before -> $bh_dirt_src_after"
[ $(( bh_dirt_after - bh_dirt_before )) -ge 3 ] || fail "the dirt-filtered channel moved $(( bh_dirt_after - bh_dirt_before )) dirt"
[ "$bh_dirt_src_after" -lt "$bh_dirt_src_before" ] || fail "the source dirt did not drain after the first drop"
# A second shift-right click empties the slot: the stone is accepted again.
ctl interact 1 100 1 >/dev/null
ctl wait 15
screen_json=$(ctl screen)
case "$screen_json" in *"XNet Controller"*) ;; *) fail "the controller screen did not open again (screen: $screen_json)" ;; esac
filter_slot=$(ctl screen | jq -r '[.slots[] | select(.slot >= 300)] | sort_by(.slot)[9].slot // -1')
ctl click "slot-$filter_slot" right shift >/dev/null
ctl wait 15
bh_second=$(slot_item 9)
echo "  filter slot after the second shift-right click: $bh_second"
[ "$bh_second" = "none" ] || fail "the filter slot shows $bh_second after the second drop (expected none)"
ctl close >/dev/null
ctl wait 5
# Window 2: only stone in the source - it moves again now the filter is empty.
bh_charge
fresh_chest 0 0
ctl wait 2 >/dev/null
ctl container 0 100 0 minecraft:stone 16 >/dev/null
ctl wait 2 >/dev/null
bh2_sink_before=$(( $(count 5 100 0 minecraft:stone) + $(count 3 100 2 minecraft:stone) ))
bh2_source_before=$(count 0 100 0 minecraft:stone)
ctl wait 100
bh2_sink_after=$(( $(count 5 100 0 minecraft:stone) + $(count 3 100 2 minecraft:stone) ))
bh2_source_after=$(count 0 100 0 minecraft:stone)
echo "  after the second drop, stone only: destination +$(( bh2_sink_after - bh2_sink_before )), source $bh2_source_before -> $bh2_source_after"
[ $(( bh2_sink_after - bh2_sink_before )) -ge 3 ] || fail "the emptied filter moved $(( bh2_sink_after - bh2_sink_before )) stone"
[ "$bh2_source_after" -lt "$bh2_source_before" ] || fail "the stone did not move again after the second drop"
# Clear up: the filters on every side and the source.
for bh_pair in "west:1 100 0" "east:4 100 0" "south:3 100 1"; do
    say "xnet filter 1 100 1 0 ${bh_pair#*:} ${bh_pair%%:*} -"
done
ctl wait 3 >/dev/null
fresh_chest 0 0
ctl wait 2 >/dev/null

echo "== BI: the filter's blacklist toggle from the controller screen (screenblacklist) =="
slot_item() { ctl screen | jq -r --argjson n "$1" '[.slots[] | select(.slot >= 300)] | sort_by(.slot)[$n].item // "none"'; }
# The A fixture (controller 1,100,1; channel 0 item with three connector
# sides). Upstream's item connector editor draws the TAG_BLACKLIST toggle
# beside its filter grid (ItemConnectorSettings.createGui:199-203); update
# stores the boolean and drops the cached matcher (:325,332), so getMatcher
# rebuilds an ItemFilterCache whose match answers match != blacklistMode.
# The reduced menu carries it on the middle click of the channel's filter
# ghost slot - mode 3 CLONE, button 2, the pair the add/clear rule, the index
# cycle and the entry drop leave free (a slot middle click is the creative
# pick-block).
for bi_pair in "west:1 100 0" "east:4 100 0" "south:3 100 1"; do
    say "xnet filter 1 100 1 0 ${bi_pair#*:} ${bi_pair%%:*} -"
done
say "xnet blacklist 1 100 1 0 1 100 0 west off"
say "xnet filter 1 100 1 0 1 100 0 west minecraft:stone"
ctl wait 3 >/dev/null
bi_charge() {
    local held charge
    read -r held _ _ <<< "$(snap_energy 1 100 1)"
    charge=$(( 100000 - held < 4000 ? 100000 - held : 4000 ))
    if [ "$charge" -gt 0 ]; then
        say "xnet charge 1 100 1 $charge"
        ctl wait 3 >/dev/null
    fi
}
# Window 0: the whitelist takes the stone it names.
bi_charge
fresh_chest 0 0
fresh_chest 5 0
fresh_chest 3 2
ctl wait 2 >/dev/null
ctl container 0 100 0 minecraft:stone 8 >/dev/null
ctl wait 2 >/dev/null
bi_wl_before=$(( $(count 5 100 0 minecraft:stone) + $(count 3 100 2 minecraft:stone) ))
ctl wait 100
bi_wl_after=$(( $(count 5 100 0 minecraft:stone) + $(count 3 100 2 minecraft:stone) ))
echo "  whitelist stone: destination +$(( bi_wl_after - bi_wl_before ))"
[ $(( bi_wl_after - bi_wl_before )) -ge 3 ] || fail "the whitelist channel moved $(( bi_wl_after - bi_wl_before )) stone"
# The middle click on channel 0's filter slot flips every item side's toggle.
ctl command "execute in minecraft:the_end run tp @s 1.5 101 1.5" >/dev/null
ctl wait 10
ctl look-at block 1 100 1 >/dev/null
ctl wait 5
ctl interact 1 100 1 >/dev/null
ctl wait 15
screen_json=$(ctl screen)
case "$screen_json" in *"XNet Controller"*) ;; *) fail "the controller screen did not open at the A fixture (screen: $screen_json)" ;; esac
filter_slot=$(ctl screen | jq -r '[.slots[] | select(.slot >= 300)] | sort_by(.slot)[9].slot // -1')
[ "$filter_slot" != "-1" ] || fail "no channel-0 filter slot in the controller screen"
ctl ui | jq -e --arg id "slot-$filter_slot" '.widgets[] | select(.id == $id)' >/dev/null \
    || fail "the channel-0 filter slot is not a clickable widget (id slot-$filter_slot)"
bi_shown=$(slot_item 9)
echo "  filter slot before the middle click: $bi_shown"
[ "$bi_shown" = "minecraft:stone" ] || fail "the filter slot shows $bi_shown before the middle click (expected minecraft:stone)"
ctl click "slot-$filter_slot" middle >/dev/null
ctl wait 15
ctl screenshot "${SHOT_DIR:-$(dirname "$SOCK")}/xnet-screenblacklist.png" >/dev/null
echo "  screenshot: ${SHOT_DIR:-$(dirname "$SOCK")}/xnet-screenblacklist.png"
# One guarded snapshot of the newest /xnet info block: the west entry must now
# read the blacklist form ("not <items>") of the same stone.
say "xnet info 1 100 1"
ctl wait 3 >/dev/null
info_snapshot=$(ctl messages 30 2>/dev/null | jq -r '.chat[]' 2>/dev/null | awk '{print} /at 1,100,1: network /{exit}') || true
bi_west=$(printf '%s\n' "$info_snapshot" | grep "at 1,100,1: channel 0 1,100,0 west " | head -1) || true
echo "  west entry after the middle click: $bi_west"
case "$bi_west" in *"filter not minecraft:stone"*) ;; *) fail "the west entry does not read a blacklist for stone after the middle click: $bi_west" ;; esac
if [ "$SELFTEST" = screenblacklist ]; then
    case "$bi_west" in
        *"filter not minecraft:stone"*) fail "SELFTEST: the west entry reads a blacklist for stone after the middle click, so the check is alive" ;;
    esac
fi
ctl close >/dev/null
ctl wait 5
# Window 1: the blacklist keeps the stone and lets the dirt through.
bi_charge
fresh_chest 0 0
fresh_chest 5 0
fresh_chest 3 2
ctl wait 2 >/dev/null
ctl container 0 100 0 minecraft:stone 16 >/dev/null
ctl container 0 100 0 minecraft:dirt 16 >/dev/null
ctl wait 2 >/dev/null
bi_bl_stone_before=$(( $(count 5 100 0 minecraft:stone) + $(count 3 100 2 minecraft:stone) ))
bi_bl_dirt_before=$(( $(count 5 100 0 minecraft:dirt) + $(count 3 100 2 minecraft:dirt) ))
bi_bl_src_stone_before=$(count 0 100 0 minecraft:stone)
ctl wait 100
bi_bl_stone_after=$(( $(count 5 100 0 minecraft:stone) + $(count 3 100 2 minecraft:stone) ))
bi_bl_dirt_after=$(( $(count 5 100 0 minecraft:dirt) + $(count 3 100 2 minecraft:dirt) ))
bi_bl_src_stone_after=$(count 0 100 0 minecraft:stone)
echo "  blacklist stone: destination stone +$(( bi_bl_stone_after - bi_bl_stone_before )), dirt +$(( bi_bl_dirt_after - bi_bl_dirt_before )); source stone $bi_bl_src_stone_before -> $bi_bl_src_stone_after"
[ "$bi_bl_stone_after" = "$bi_bl_stone_before" ] || fail "the blacklist moved $(( bi_bl_stone_after - bi_bl_stone_before )) stone"
[ $(( bi_bl_dirt_after - bi_bl_dirt_before )) -ge 3 ] || fail "the blacklist blocked the dirt too ($(( bi_bl_dirt_after - bi_bl_dirt_before )) moved)"
[ "$bi_bl_src_stone_after" = "$bi_bl_src_stone_before" ] || fail "the blacklist took stone from the source ($bi_bl_src_stone_before -> $bi_bl_src_stone_after)"
# Clear up: the toggle and the filters on every side, and the source.
say "xnet blacklist 1 100 1 0 1 100 0 west off"
for bi_pair in "west:1 100 0" "east:4 100 0" "south:3 100 1"; do
    say "xnet filter 1 100 1 0 ${bi_pair#*:} ${bi_pair%%:*} -"
done
ctl wait 3 >/dev/null
fresh_chest 0 0
ctl wait 2 >/dev/null

echo "== BJ: the connector screen's per-side filter ghost slot (connectorfilter) =="
# The A fixture (controller 1,100,1; channel 0 item; the west extractor at
# 1,100,0). Upstream's per-side item editor opens from the controller's
# channel editor (GuiController.refreshConnectorEditor ->
# ItemConnectorSettings.createGui): an 18-slot ghost filter grid for ONE
# connector side, and update:330-331 writes each clicked slot back with
# matcher = null (:332), so getMatcher rebuilds from what remains. The
# reduced connector menu carries it as a second row, one slot per side:
# a click with dirt held writes dirt on that side's entry, a right click
# empties it.
say "xnet channel 1 100 1 0 item"
say "xnet channel 1 100 1 0 enabled on"
say "xnet connector 1 100 1 0 1 100 0 west ext"
for bj_pair in "west:1 100 0" "east:4 100 0" "south:3 100 1"; do
    say "xnet filter 1 100 1 0 ${bj_pair#*:} ${bj_pair%%:*} -"
done
ctl wait 3 >/dev/null
# Hold dirt: the ghost slot's source when the cursor is empty (closing a
# screen returns the cursor stack to the inventory, as BC measured).
ctl command "item replace entity @s hotbar.0 with minecraft:dirt" >/dev/null
ctl select 1 >/dev/null
ctl wait 3
ctl command "execute in minecraft:the_end run tp @s 1.5 101 1.5" >/dev/null
ctl wait 10
ctl look-at block 1 100 0 >/dev/null
ctl wait 5
ctl interact 1 100 0 >/dev/null
ctl wait 15
screen_json=$(ctl screen)
case "$screen_json" in *"XNet Connector"*) ;; *) fail "the connector screen did not open at 1,100,0 (screen: $screen_json)" ;; esac
# The second row's fifth slot is the west side's filter ghost slot (menu
# index 13 = 9 + the FACE_NAMES index of west).
filter_slot=$(ctl screen | jq -r '[.slots[] | select(.slot >= 300)] | sort_by(.slot)[13].slot // -1')
[ "$filter_slot" != "-1" ] || fail "no west filter slot in the connector screen's second row"
bj_before=$(slot_item 13)
echo "  west filter slot before the click: $bj_before"
[ "$bj_before" = "none" ] || fail "the west filter slot shows $bj_before before the click (expected none)"
ctl click-slot "$filter_slot" >/dev/null
ctl wait 15
bj_after=$(slot_item 13)
echo "  west filter slot after the click: $bj_after"
[ "$bj_after" = "minecraft:dirt" ] || fail "the west filter slot shows $bj_after after the click (expected minecraft:dirt)"
# One guarded snapshot of the newest /xnet info block: the west entry must
# now filter the dirt.
say "xnet info 1 100 1"
ctl wait 3 >/dev/null
info_snapshot=$(ctl messages 30 2>/dev/null | jq -r '.chat[]' 2>/dev/null | awk '{print} /at 1,100,1: network /{exit}') || true
bj_west=$(printf '%s\n' "$info_snapshot" | grep "at 1,100,1: channel 0 1,100,0 west " | head -1) || true
echo "  west entry after the click: $bj_west"
case "$bj_west" in *"filter minecraft:dirt"*) ;; *) fail "the west entry does not filter dirt after the click: $bj_west" ;; esac
if [ "$SELFTEST" = connectorfilter ]; then
    case "$bj_west" in
        *"filter minecraft:dirt"*) fail "SELFTEST: the west entry reads the dirt filter after the click, so the check is alive" ;;
    esac
fi
ctl screenshot "${SHOT_DIR:-$(dirname "$SOCK")}/xnet-connectorfilter.png" >/dev/null
echo "  screenshot: ${SHOT_DIR:-$(dirname "$SOCK")}/xnet-connectorfilter.png"
ctl close >/dev/null
ctl wait 5
bj_charge() {
    local held charge
    read -r held _ _ <<< "$(snap_energy 1 100 1)"
    charge=$(( 100000 - held < 4000 ? 100000 - held : 4000 ))
    if [ "$charge" -gt 0 ]; then
        say "xnet charge 1 100 1 $charge"
        ctl wait 3 >/dev/null
    fi
}
# Window 1: stone and dirt in the source - only the dirt the filter names moves.
bj_charge
fresh_chest 0 0
fresh_chest 5 0
fresh_chest 3 2
ctl wait 2 >/dev/null
ctl container 0 100 0 minecraft:stone 16 >/dev/null
ctl container 0 100 0 minecraft:dirt 16 >/dev/null
ctl wait 2 >/dev/null
bj_stone_before=$(count 0 100 0 minecraft:stone)
bj_dirt_dst_before=$(( $(count 5 100 0 minecraft:dirt) + $(count 3 100 2 minecraft:dirt) ))
ctl wait 100
bj_stone_after=$(count 0 100 0 minecraft:stone)
bj_dirt_dst_after=$(( $(count 5 100 0 minecraft:dirt) + $(count 3 100 2 minecraft:dirt) ))
echo "  filtered window: source stone $bj_stone_before -> $bj_stone_after, destination dirt +$(( bj_dirt_dst_after - bj_dirt_dst_before ))"
[ "$bj_stone_after" = "$bj_stone_before" ] || fail "the filtered channel moved stone ($bj_stone_before -> $bj_stone_after)"
[ $(( bj_dirt_dst_after - bj_dirt_dst_before )) -ge 3 ] || fail "the dirt-filtered channel moved $(( bj_dirt_dst_after - bj_dirt_dst_before )) dirt"
# Window 2: the right click clears that side's filter - stone moves again.
ctl interact 1 100 0 >/dev/null
ctl wait 15
screen_json=$(ctl screen)
case "$screen_json" in *"XNet Connector"*) ;; *) fail "the connector screen did not open again (screen: $screen_json)" ;; esac
filter_slot=$(ctl screen | jq -r '[.slots[] | select(.slot >= 300)] | sort_by(.slot)[13].slot // -1')
ctl click-slot "$filter_slot" right >/dev/null
ctl wait 15
bj_cleared=$(slot_item 13)
echo "  west filter slot after the right click: $bj_cleared"
[ "$bj_cleared" = "none" ] || fail "the west filter slot shows $bj_cleared after the right click (expected none)"
ctl close >/dev/null
ctl wait 5
bj_charge
bj2_sink_before=$(( $(count 5 100 0 minecraft:stone) + $(count 3 100 2 minecraft:stone) ))
for _ in $(seq 1 60); do
    [ $(( $(count 5 100 0 minecraft:stone) + $(count 3 100 2 minecraft:stone) )) -ge $(( bj2_sink_before + 4 )) ] && break
    ctl wait 20 >/dev/null
done
bj2_sink_after=$(( $(count 5 100 0 minecraft:stone) + $(count 3 100 2 minecraft:stone) ))
echo "  cleared: destination stone +$(( bj2_sink_after - bj2_sink_before )) (expected at least 4)"
[ "$bj2_sink_after" -ge $(( bj2_sink_before + 4 )) ] || fail "the cleared side moved only $(( bj2_sink_after - bj2_sink_before )) stone"
# Clear up: the held item, the side filters and the source.
ctl command "item replace entity @s hotbar.0 with minecraft:air" >/dev/null
for bj_pair in "west:1 100 0" "east:4 100 0" "south:3 100 1"; do
    say "xnet filter 1 100 1 0 ${bj_pair#*:} ${bj_pair%%:*} -"
done
ctl wait 3 >/dev/null
fresh_chest 0 0
ctl wait 2 >/dev/null

echo "== BK: the connector screen's per-side mode switch (connectormode) =="
# The A fixture (controller 1,100,1; channel 0 item; the west extractor at
# 1,100,0). Upstream's per-side editor draws the TAG_MODE choice
# (ItemConnectorSettings.createGui:181, INS/EXT) and update:314 stores the
# clicked value. The reduced connector menu carries it on the shift-left
# click of the first row's side slot: that side's entry flips insert <->
# extract, so the extractor becomes an inserter into the chest behind it.
say "xnet channel 1 100 1 0 item"
say "xnet channel 1 100 1 0 enabled on"
say "xnet connector 1 100 1 0 1 100 0 west ext"
say "xnet connector 1 100 1 0 4 100 0 east ins"
for bk_pair in "west:1 100 0" "east:4 100 0" "south:3 100 1"; do
    say "xnet filter 1 100 1 0 ${bk_pair#*:} ${bk_pair%%:*} -"
    say "xnet blacklist 1 100 1 0 ${bk_pair#*:} ${bk_pair%%:*} off"
done
# The south inserter sorts before the east one, so it would take the stone
# first; a dirt filter refuses the stone and keeps the east chest the one
# measured destination.
say "xnet filter 1 100 1 0 3 100 1 south minecraft:dirt"
ctl wait 3 >/dev/null
bk_charge() {
    local held charge
    read -r held _ _ <<< "$(snap_energy 1 100 1)"
    charge=$(( 100000 - held < 4000 ? 100000 - held : 4000 ))
    if [ "$charge" -gt 0 ]; then
        say "xnet charge 1 100 1 $charge"
        ctl wait 3 >/dev/null
    fi
}
# The connector screen at X,100,Z, opened fresh for every gesture: the screen
# edits the entries naming the sides of the connector it was opened on.
bk_open_screen() { # X Z
    ctl command "execute in minecraft:the_end run tp @s $1.5 101 $(($2 + 1)).5" >/dev/null
    ctl wait 10
    ctl look-at block "$1" 100 "$2" >/dev/null
    ctl wait 5
    ctl interact "$1" 100 "$2" >/dev/null
    ctl wait 15
    local screen_json
    screen_json=$(ctl screen)
    case "$screen_json" in *"XNet Connector"*) ;; *) fail "the connector screen did not open at $1,100,$2 (screen: $screen_json)" ;; esac
}
# One entry line ("<connector> <side> ...") of the newest /xnet info block.
bk_entry() { # "X,Y,Z side"
    say "xnet info 1 100 1"
    ctl wait 3 >/dev/null
    info_snapshot=$(ctl messages 30 2>/dev/null | jq -r '.chat[]' 2>/dev/null | awk '{print} /at 1,100,1: network /{exit}') || true
    printf '%s\n' "$info_snapshot" | grep "at 1,100,1: channel 0 $1 " | head -1 || true
}
# Window 0: the extractor feeds the destination, so the chest behind the
# west side holds the stone the flip will stop.
bk_charge
fresh_chest 0 0
fresh_chest 5 0
ctl wait 2 >/dev/null
ctl container 0 100 0 minecraft:stone 16 >/dev/null
ctl wait 2 >/dev/null
bk0_src_before=$(count 0 100 0 minecraft:stone)
bk0_dst_before=$(count 5 100 0 minecraft:stone)
ctl wait 100
bk0_src_after=$(count 0 100 0 minecraft:stone)
bk0_dst_after=$(count 5 100 0 minecraft:stone)
echo "  before the flip: source stone $bk0_src_before -> $bk0_src_after, destination +$(( bk0_dst_after - bk0_dst_before ))"
[ $(( bk0_dst_after - bk0_dst_before )) -ge 5 ] || fail "the extractor moved $(( bk0_dst_after - bk0_dst_before )) stone before the flip"
# Screen 1: the shift-left click on west's side slot (the first row's index 4).
bk_open_screen 1 0
west_side_slot=$(ctl screen | jq -r '[.slots[] | select(.slot >= 300)] | sort_by(.slot)[4].slot // -1')
[ "$west_side_slot" != "-1" ] || fail "no west side slot in the connector screen's first row"
ctl click-slot "$west_side_slot" shift >/dev/null
ctl wait 15
# The west entry must now read insert (one guarded snapshot of the newest
# /xnet info block).
bk_west=$(bk_entry "1,100,0 west")
echo "  west entry after the shift click: $bk_west"
case "$bk_west" in *"1,100,0 west insert"*) ;; *) fail "the west entry does not read insert after the shift click: $bk_west" ;; esac
ctl screenshot "${SHOT_DIR:-$(dirname "$SOCK")}/xnet-connectormode.png" >/dev/null
echo "  screenshot: ${SHOT_DIR:-$(dirname "$SOCK")}/xnet-connectormode.png"
if [ "$SELFTEST" = connectormode ]; then
    case "$bk_west" in
        *"1,100,0 west insert"*) fail "SELFTEST: the west entry reads insert after the shift click, so the check is alive" ;;
    esac
fi
ctl close >/dev/null
ctl wait 5
# Window 1: with the west side an inserter and no extractor left, the stone
# stays in the source and the destination gets nothing.
bk_charge
bk1_src_before=$(count 0 100 0 minecraft:stone)
bk1_dst_before=$(count 5 100 0 minecraft:stone)
ctl wait 100
bk1_src_after=$(count 0 100 0 minecraft:stone)
bk1_dst_after=$(count 5 100 0 minecraft:stone)
echo "  after the flip, source stone $bk1_src_before -> $bk1_src_after, destination $bk1_dst_before -> $bk1_dst_after"
[ "$bk1_src_after" = "$bk1_src_before" ] || fail "the flipped side kept extracting ($bk1_src_before -> $bk1_src_after)"
[ "$bk1_dst_after" = "$bk1_dst_before" ] || fail "the destination received $(( bk1_dst_after - bk1_dst_before )) stone with no extractor"
# Screen 2: the east connector's own screen flips its east side to extract,
# so the west side (an inserter now) receives into the chest behind it.
bk_open_screen 4 0
east_side_slot=$(ctl screen | jq -r '[.slots[] | select(.slot >= 300)] | sort_by(.slot)[5].slot // -1')
[ "$east_side_slot" != "-1" ] || fail "no east side slot in the connector screen's first row"
ctl click-slot "$east_side_slot" shift >/dev/null
ctl wait 15
bk_east=$(bk_entry "4,100,0 east")
echo "  east entry after its shift click: $bk_east"
case "$bk_east" in *"4,100,0 east extract"*) ;; *) fail "the east entry does not read extract after the shift click: $bk_east" ;; esac
ctl close >/dev/null
ctl wait 5
bk_charge
bk2_src_before=$(count 5 100 0 minecraft:stone)
bk2_dst_before=$(count 0 100 0 minecraft:stone)
ctl wait 100
bk2_src_after=$(count 5 100 0 minecraft:stone)
bk2_dst_after=$(count 0 100 0 minecraft:stone)
echo "  with east extracting, the west chest receives: $bk2_dst_before -> $bk2_dst_after (east source $bk2_src_before -> $bk2_src_after)"
[ $(( bk2_dst_after - bk2_dst_before )) -ge 3 ] || fail "the flipped west side inserted $(( bk2_dst_after - bk2_dst_before )) stone"
[ "$bk2_src_after" -lt "$bk2_src_before" ] || fail "the east extractor took nothing ($bk2_src_before -> $bk2_src_after)"
# Screen 3: a second shift click on west restores the extractor; the east side
# goes back to insert by command (its screen click is proven in screen 2).
bk_open_screen 1 0
west_side_slot=$(ctl screen | jq -r '[.slots[] | select(.slot >= 300)] | sort_by(.slot)[4].slot // -1')
ctl click-slot "$west_side_slot" shift >/dev/null
ctl wait 15
bk_west_back=$(bk_entry "1,100,0 west")
echo "  west entry after the second click: $bk_west_back"
case "$bk_west_back" in *"1,100,0 west extract"*) ;; *) fail "the west entry does not read extract after the second click: $bk_west_back" ;; esac
ctl close >/dev/null
ctl wait 5
say "xnet connector 1 100 1 0 4 100 0 east ins"
ctl wait 3 >/dev/null
# Window 3: restored, the extractor feeds the destination again.
bk_charge
bk3_dst_before=$(count 5 100 0 minecraft:stone)
ctl wait 100
bk3_dst_after=$(count 5 100 0 minecraft:stone)
echo "  restored: destination stone +$(( bk3_dst_after - bk3_dst_before ))"
[ $(( bk3_dst_after - bk3_dst_before )) -ge 3 ] || fail "after restoring the mode the channel moved $(( bk3_dst_after - bk3_dst_before )) stone"
# Clear up: the sides, the south filter and the source.
say "xnet connector 1 100 1 0 1 100 0 west ext"
say "xnet connector 1 100 1 0 4 100 0 east ins"
say "xnet filter 1 100 1 0 3 100 1 south -"
ctl wait 3 >/dev/null
fresh_chest 0 0
ctl wait 2 >/dev/null

echo "== BL: the connector screen's per-side priority widget (connectorpriority) =="
# The A fixture (controller 1,100,1; channel 0 item; the west extractor at
# 1,100,0; the inserter sides east 4,100,0 and south 3,100,1, each reaching
# its own chest). Upstream's per-side editor draws TAG_PRIORITY as an integer
# field (ItemConnectorSettings.createGui:191) and update:326 stores it; the
# channel re-sorts its inserters by priority on every operation
# (ItemChannelSettings.updateCache:480). The reduced connector menu carries it
# on the shift-right click of the first row's side slot.
say "xnet channel 1 100 1 0 item"
say "xnet channel 1 100 1 0 enabled on"
say "xnet mode 1 100 1 0 priority"
say "xnet connector 1 100 1 0 1 100 0 west ext"
say "xnet connector 1 100 1 0 4 100 0 east ins"
say "xnet connector 1 100 1 0 3 100 1 south ins"
for bl_pair in "west:1 100 0" "east:4 100 0" "south:3 100 1"; do
    say "xnet filter 1 100 1 0 ${bl_pair#*:} ${bl_pair%%:*} -"
    say "xnet blacklist 1 100 1 0 ${bl_pair#*:} ${bl_pair%%:*} off"
    say "xnet priority 1 100 1 0 ${bl_pair#*:} ${bl_pair%%:*} 0"
done
ctl wait 3 >/dev/null
# Screen 1: one shift-right click on east's side slot cycles its priority.
bk_open_screen 4 0
east_side_slot=$(ctl screen | jq -r '[.slots[] | select(.slot >= 300)] | sort_by(.slot)[5].slot // -1')
[ "$east_side_slot" != "-1" ] || fail "no east side slot in the connector screen's first row"
ctl click-slot "$east_side_slot" right shift >/dev/null
ctl wait 15
bl_east=$(bk_entry "4,100,0 east")
echo "  east entry after the shift-right click: $bl_east"
case "$bl_east" in *"4,100,0 east insert, 1 item every 10 ticks, priority 1"*) ;; *) fail "the east entry does not read priority 1 after the shift-right click: $bl_east" ;; esac
ctl screenshot "${SHOT_DIR:-$(dirname "$SOCK")}/xnet-connectorpriority.png" >/dev/null
echo "  screenshot: ${SHOT_DIR:-$(dirname "$SOCK")}/xnet-connectorpriority.png"
if [ "$SELFTEST" = connectorpriority ]; then
    case "$bl_east" in
        *"priority 1"*) fail "SELFTEST: the east entry reads priority 1 after the shift-right click, so the check is alive" ;;
    esac
fi
ctl close >/dev/null
ctl wait 5
# Window 1: east at priority 1 outranks south at 0, so east takes all ten.
bk_charge
fresh_chest 0 0
fresh_chest 5 0
fresh_chest 3 2
ctl wait 2 >/dev/null
refill 0 100 0 10
ctl wait 120
bl1_e=$(count 5 100 0 minecraft:stone)
bl1_s=$(count 3 100 2 minecraft:stone)
echo "  priority 1 window: east $bl1_e, south $bl1_s (source $(count 0 100 0 minecraft:stone))"
[ "$bl1_e" = 10 ] || fail "the priority-1 east inserter took $bl1_e of 10 stone"
[ "$bl1_s" = 0 ] || fail "the south inserter took $bl1_s stone a higher priority wanted"
# Nine more clicks wrap the widget back to 0 (its cycle is 0..9).
bk_open_screen 4 0
for _ in $(seq 1 9); do
    ctl click-slot "$east_side_slot" right shift >/dev/null
    ctl wait 3
done
ctl wait 10
bl_east_wrapped=$(bk_entry "4,100,0 east")
echo "  east entry after the wrap: $bl_east_wrapped"
case "$bl_east_wrapped" in *"priority 0"*) ;; *) fail "the east entry did not wrap back to priority 0: $bl_east_wrapped" ;; esac
ctl close >/dev/null
ctl wait 5
# Window 2: with both at 0 the south side sorts first again and takes all ten.
bk_charge
fresh_chest 0 0
fresh_chest 5 0
fresh_chest 3 2
ctl wait 2 >/dev/null
refill 0 100 0 10
ctl wait 120
bl2_e=$(count 5 100 0 minecraft:stone)
bl2_s=$(count 3 100 2 minecraft:stone)
echo "  wrapped window: east $bl2_e, south $bl2_s (source $(count 0 100 0 minecraft:stone))"
[ "$bl2_s" = 10 ] || fail "the south inserter took $bl2_s of 10 stone after the wrap"
[ "$bl2_e" = 0 ] || fail "the east inserter took $bl2_e stone at equal priority"
# Clear up: the sides and the source.
say "xnet connector 1 100 1 0 4 100 0 east ins"
say "xnet connector 1 100 1 0 3 100 1 south ins"
ctl wait 3 >/dev/null
fresh_chest 0 0
ctl wait 2 >/dev/null

echo "== P: the carried ids, recipes, loot and tags (the parity rule) =="
echo "  every carried item is give-able and reads back"
ctl command "clear @s" >/dev/null
for id in xnet:controller xnet:connector_blue xnet:netcable_blue xnet:advanced_connector_blue xnet:netcable_red xnet:connector_red xnet:netcable_yellow xnet:connector_yellow xnet:netcable_green xnet:connector_green xnet:netcable_routing xnet:connector_routing xnet:advanced_connector_red xnet:advanced_connector_yellow xnet:advanced_connector_green xnet:advanced_connector_routing xnet:router xnet:wireless_router xnet:antenna xnet:antenna_base xnet:antenna_dish xnet:facade xnet:redstone_proxy xnet:redstone_proxy_upd; do
    ctl give "$id" 1 >/dev/null || fail "give $id failed"
done
ctl wait 4
for id in xnet:controller xnet:connector_blue xnet:netcable_blue xnet:advanced_connector_blue xnet:netcable_red xnet:connector_red xnet:netcable_yellow xnet:connector_yellow xnet:netcable_green xnet:connector_green xnet:netcable_routing xnet:connector_routing xnet:advanced_connector_red xnet:advanced_connector_yellow xnet:advanced_connector_green xnet:advanced_connector_routing xnet:router xnet:wireless_router xnet:antenna xnet:antenna_base xnet:antenna_dish xnet:facade xnet:redstone_proxy xnet:redstone_proxy_upd; do
    [ "$(item_count "$id")" -ge 1 ] || fail "$id did not arrive in the inventory"
done
echo "  24/24 items give and read back"

# The blue cable blocks declare no item of their own (upstream's netcable and
# connector blocks are colourless; the blue ITEM carries the colour): a give
# of those block ids must be refused. The red blocks are the opposite shape
# by construction here: block_item names the item with the same id
# (xnet:netcable_red / xnet:connector_red), so those ids are give-able and
# place their blocks in the red place leg below.
for id in xnet:netcable xnet:connector xnet:advanced_connector; do
    if ctl give "$id" 1 >/dev/null 2>&1; then
        fail "$id is give-able, but the blue block declares no item"
    fi
done
echo "  xnet:netcable and xnet:connector have no item, as their blocks declare"
if ctl give xnet:not_an_item 1 >/dev/null 2>&1; then
    fail "an unknown item id was give-able"
fi
echo "  an unknown id is refused"

# The controller's item places its block.
ctl command "clear @s" >/dev/null
ctl command "execute in minecraft:the_end run tp @s 44.5 100 2.5" >/dev/null
ctl wait 3
ctl give xnet:controller 1 >/dev/null || fail "give xnet:controller failed"
ctl wait 3
ctl select 1 >/dev/null || true
ctl wait 2
ctl place 44 100 0 --item xnet:controller >/dev/null || fail "cannot place xnet:controller"
ctl wait 3
state=$(ctl block 44 100 0 | jq -r '.state // .name // "unknown"')
echo "  placed xnet:controller: $state"
case "$state" in xnet:controller*) ;; *) fail "the controller item placed $state" ;; esac
# At pin 11cd443 the blue items name their block (`"block"` in the item JSONs,
# upstream's BaseBlockItem colour items), so each places its block; a plain
# paper item (their template) places nothing, as the differential. The cable
# and connector blocks use the chorus_plant template, whose survival rule
# (pin `block_survival.rs`, Rule::ChorusPlant) requires a
# `minecraft:supports_chorus_plant` support below (end stone family), so the
# two cells get end-stone supports — the template artefact recorded in
# notes.md, not the item link under test. The player stands clear of the
# target cells (z=5) so no placement lands in the player's own cell.
ctl command "execute in minecraft:the_end run tp @s 44.5 100 4.5" >/dev/null
ctl command "execute in minecraft:the_end run setblock 44 99 2 minecraft:end_stone" >/dev/null
ctl command "execute in minecraft:the_end run setblock 44 99 3 minecraft:end_stone" >/dev/null
ctl command "execute in minecraft:the_end run setblock 44 99 1 minecraft:end_stone" >/dev/null
ctl wait 3
for spec in "advanced_connector_blue:xnet:advanced_connector:1" "connector_blue:xnet:connector:2" "netcable_blue:xnet:netcable:3"; do
    item=xnet:${spec%%:*}
    rest=${spec#*:}
    block=${rest%%:*}
    z=${rest##*:}
    ctl command "clear @s" >/dev/null
    ctl give "$item" 1 >/dev/null || fail "give $item failed"
    ctl wait 3
    ctl command "execute in minecraft:the_end run setblock 44 100 $z minecraft:air" >/dev/null
    place_reply=$(ctl place 44 100 "$z" --item "$item" 2>&1) || fail "cannot place $item: $place_reply"
    ctl wait 3
    state=$(ctl block 44 100 "$z" | jq -r '.state // .name // "unknown"')
    echo "  placed $item: $state"
    case "$state" in "$block"*) ;; *) fail "the $item item placed $state, expected $block" ;; esac
done
# The red pair places its own blocks south of the player (own tp + supports,
# the chorus-plant template's survival rule as above). Cells z=10/11: z=7 is
# the G-phase controller and z=8 an H-phase connector, both still standing.
ctl command "execute in minecraft:the_end run tp @s 44.5 100 12.5" >/dev/null
ctl command "execute in minecraft:the_end run setblock 44 99 10 minecraft:end_stone" >/dev/null
ctl command "execute in minecraft:the_end run setblock 44 99 11 minecraft:end_stone" >/dev/null
ctl wait 3
for spec in "netcable_red:xnet:netcable_red:11" "connector_red:xnet:connector_red:10"; do
    item=xnet:${spec%%:*}
    rest=${spec#*:}
    block=${rest%%:*}
    z=${rest##*:}
    ctl command "clear @s" >/dev/null
    ctl give "$item" 1 >/dev/null || fail "give $item failed"
    ctl wait 3
    ctl command "execute in minecraft:the_end run setblock 44 100 $z minecraft:air" >/dev/null
    place_reply=$(ctl place 44 100 "$z" --item "$item" 2>&1) || fail "cannot place $item: $place_reply"
    ctl wait 3
    state=$(ctl block 44 100 "$z" | jq -r '.state // .name // "unknown"')
    echo "  placed $item: $state"
    case "$state" in "$block"*) ;; *) fail "the $item item placed $state, expected $block" ;; esac
done
# The yellow, green and routing pairs place their own blocks the same way,
# one column east each (x=45 yellow, x=46 green, x=47 routing) so no cell
# collides with the red pair at x=44 or the colours2 networks. At 26.4.1 the
# AD-phase controller left at 45,101,12 occludes the player standing at
# 45.5,101,12.5 while aiming at the 45,99,11 support, so clear it (nothing
# after D reads it; the connector below stays as the standing surface).
ctl command "execute in minecraft:the_end run setblock 45 101 12 minecraft:air" >/dev/null
ctl wait 2
for xspec in "45:yellow" "46:green" "47:routing"; do
    xpos=${xspec%%:*}
    cname=${xspec#*:}
    ctl command "execute in minecraft:the_end run setblock $xpos 99 10 minecraft:end_stone" >/dev/null
    ctl command "execute in minecraft:the_end run setblock $xpos 99 11 minecraft:end_stone" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $xpos.5 101 12.5" >/dev/null
    ctl wait 2
    for spec in "netcable_$cname:xnet:netcable_$cname:11" "connector_$cname:xnet:connector_$cname:10"; do
        item=xnet:${spec%%:*}
        rest=${spec#*:}
        block=${rest%%:*}
        z=${rest##*:}
        ctl command "clear @s" >/dev/null
        ctl give "$item" 1 >/dev/null || fail "give $item failed"
        ctl wait 3
        ctl place "$xpos" 100 "$z" --item "$item" >/dev/null || fail "cannot place $item"
        ctl wait 3
        state=$(ctl block "$xpos" 100 "$z" | jq -r '.state // .name // "unknown"')
        echo "  placed $item: $state"
        case "$state" in "$block"*) ;; *) fail "the $item item placed $state, expected $block" ;; esac
    done
done
# The advanced colour pairs place their own blocks the same way, one
# column east each (x=39 red, x=40 yellow, x=41 green, x=42 routing;
# x48-51 at z=10 would collide with the X yellow run).
for xspec in "39:red" "40:yellow" "41:green" "42:routing"; do
    xpos=${xspec%%:*}
    cname=${xspec#*:}
    ctl command "execute in minecraft:the_end run setblock $xpos 99 10 minecraft:end_stone" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $xpos.5 100 12.5" >/dev/null
    ctl wait 3
    item=xnet:advanced_connector_$cname
    ctl command "clear @s" >/dev/null
    ctl give "$item" 1 >/dev/null || fail "give $item failed"
    ctl wait 3
    ctl place "$xpos" 100 10 --item "$item" >/dev/null || fail "cannot place $item"
    ctl wait 3
    state=$(ctl block "$xpos" 100 10 | jq -r '.state // .name // "unknown"')
    echo "  placed $item: $state"
    case "$state" in "xnet:advanced_connector_$cname"*) ;; *) fail "the $item item placed $state, expected xnet:advanced_connector_$cname" ;; esac
done
# The router item places its block the same way, one column east.
ctl command "execute in minecraft:the_end run setblock 43 99 10 minecraft:end_stone" >/dev/null
ctl command "execute in minecraft:the_end run tp @s 43.5 100 12.5" >/dev/null
ctl wait 3
ctl command "clear @s" >/dev/null
ctl give xnet:router 1 >/dev/null || fail "give xnet:router failed"
ctl wait 3
ctl place 43 100 10 --item xnet:router >/dev/null || fail "cannot place xnet:router"
ctl wait 3
state=$(ctl block 43 100 10 | jq -r '.state // .name // "unknown"')
echo "  placed xnet:router: $state"
case "$state" in xnet:router*) ;; *) fail "the xnet:router item placed $state" ;; esac
# The wireless family places its blocks the same way (x=33..36).
for xspec in "52:wireless_router" "53:antenna" "54:antenna_base" "56:antenna_dish"; do
    xpos=${xspec%%:*}
    cname=${xspec#*:}
    ctl command "execute in minecraft:the_end run setblock $xpos 99 9 minecraft:end_stone" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $xpos.5 100 11.5" >/dev/null
    ctl wait 3
    item=xnet:$cname
    ctl command "clear @s" >/dev/null
    ctl give "$item" 1 >/dev/null || fail "give $item failed"
    ctl wait 3
    place_reply=$(ctl place "$xpos" 100 9 --item "$item" 2>&1) || fail "cannot place $item: $place_reply"
    ctl wait 3
    state=$(ctl block "$xpos" 100 9 | jq -r '.state // .name // "unknown"')
    echo "  placed $item: $state"
    case "$state" in "xnet:$cname"*) ;; *) fail "the $item item placed $state, expected xnet:$cname" ;; esac
done
# The player who places a wireless router becomes its owner (upstream's
# getOwnerUUID at publish, saved by Block.setPlacedBy): the placed one reads
# a real owner and private access, a setblock'd one has no owner, and
# /xnet owner takes the placed uuid back (the pairing compares it as text).
say "xnet info 52 100 9"
ctl wait 3 >/dev/null
placed_owner=$(ctl messages 12 | jq -r '.chat[]' | sed -n 's/^XNet wireless router at 52,100,9: .*owner \([^,]*\), .*/\1/p' | head -1)
echo "  placed wireless router owner: $placed_owner"
case "$placed_owner" in ""|none) fail "the placed wireless router has no owner: $placed_owner" ;; esac
expect_info 52 100 9 "private"
expect_info 28 101 10 "owner alice, private"
say "xnet owner 28 101 10 $placed_owner"
ctl wait 3 >/dev/null
expect_info 28 101 10 "owner $placed_owner, private"
say "xnet owner 28 101 10 alice"
ctl wait 3 >/dev/null
# Facade and proxies place their blocks the same way (z=9 row; tp one
# row south at y=101 so the place ray clears the row in between).
for xspec in "58:facade" "59:redstone_proxy" "60:redstone_proxy_upd"; do
    xpos=${xspec%%:*}
    cname=${xspec#*:}
    ctl command "execute in minecraft:the_end run setblock $xpos 99 9 minecraft:end_stone" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $xpos.5 101 10.5" >/dev/null
    ctl wait 3
    item=xnet:$cname
    ctl command "clear @s" >/dev/null
    ctl give "$item" 1 >/dev/null || fail "give $item failed"
    ctl wait 3
    ctl place "$xpos" 100 9 --item "$item" >/dev/null || fail "cannot place $item"
    ctl wait 3
    state=$(ctl block "$xpos" 100 9 | jq -r '.state // .name // "unknown"')
    echo "  placed $item: $state"
    case "$state" in "xnet:$cname"*) ;; *) fail "the $item item placed $state, expected xnet:$cname" ;; esac
done
ctl command "clear @s" >/dev/null
ctl give minecraft:paper 1 >/dev/null || fail "give minecraft:paper failed"
ctl wait 3
if ctl place 44 100 4 --item minecraft:paper >/dev/null 2>&1; then
    echo "  plain paper placed something at 44,100,4 (read back below)"
fi
ctl wait 3
state=$(ctl block 44 100 4 | jq -r '.state // .name // "unknown"')
echo "  plain paper at 44,100,4: $state"
case "$state" in minecraft:air*) ;; *) fail "a plain paper item placed $state where air was expected" ;; esac

echo "  the block and item tags match at runtime, with negatives"
ctl command "clear @s" >/dev/null
ctl give xnet:netcable_blue 1 >/dev/null
ctl give xnet:connector_blue 1 >/dev/null
ctl give xnet:advanced_connector_blue 1 >/dev/null
ctl give xnet:netcable_red 1 >/dev/null
ctl give xnet:netcable_yellow 1 >/dev/null
ctl give xnet:connector_yellow 1 >/dev/null
ctl give xnet:netcable_green 1 >/dev/null
ctl give xnet:connector_green 1 >/dev/null
ctl give xnet:netcable_routing 1 >/dev/null
ctl give xnet:connector_routing 1 >/dev/null
ctl give xnet:advanced_connector_red 1 >/dev/null
ctl give xnet:advanced_connector_yellow 1 >/dev/null
ctl give xnet:advanced_connector_green 1 >/dev/null
ctl give xnet:advanced_connector_routing 1 >/dev/null
ctl wait 3
ctl command "execute if items entity @s container.* #xnet:cables run say TAG_CABLE" >/dev/null
ctl command "execute if items entity @s container.* #xnet:connectors run say TAG_CONNECTOR" >/dev/null
ctl command "execute if items entity @s container.* #xnet:advanced_connectors run say TAG_ADVANCED" >/dev/null
ctl command "execute in minecraft:the_end if block 44 100 0 #minecraft:mineable/pickaxe run say TAG_PICKAXE" >/dev/null
ctl command "execute in minecraft:the_end run setblock 46 100 0 minecraft:dirt" >/dev/null
ctl command "execute in minecraft:the_end if block 46 100 0 #minecraft:mineable/pickaxe run say TAG_DIRT" >/dev/null
ctl wait 3
expect_chat TAG_CABLE
expect_chat TAG_CONNECTOR
expect_chat TAG_ADVANCED
expect_chat TAG_PICKAXE
if ctl messages 20 | jq -r '.chat[]' | grep -q TAG_DIRT; then
    fail "dirt matched #minecraft:mineable/pickaxe"
fi
ctl command "clear @s" >/dev/null
ctl give minecraft:dirt 1 >/dev/null
ctl wait 2
ctl command "execute if items entity @s container.* #xnet:cables run say TAG_DIRT_IS_CABLE" >/dev/null
ctl wait 2
if ctl messages 20 | jq -r '.chat[]' | grep -q TAG_DIRT_IS_CABLE; then
    fail "dirt matched #xnet:cables"
fi
echo "  xnet:cables, xnet:connectors, xnet:advanced_connectors and #minecraft:mineable/pickaxe match what they list"

echo "  the carried recipes craft in a real crafting table"
ctl command "gamemode creative @s" >/dev/null
ctl command "clear @s" >/dev/null
block_at 20 4 minecraft:crafting_table
ctl wait 5
python3 "$PORT/tools/craft_check.py" "$SOCK" "$CTL" 20 100 4 || fail "the recipe check failed"
ctl command "clear @s" >/dev/null
ctl wait 3

echo "  every loot table drops what it declares"
for spec in "netcable:xnet:netcable_blue" "connector:xnet:connector_blue" "controller:xnet:controller" "advanced_connector:xnet:advanced_connector_blue" "netcable_red:xnet:netcable_red" "connector_red:xnet:connector_red" "netcable_yellow:xnet:netcable_yellow" "connector_yellow:xnet:connector_yellow" "netcable_green:xnet:netcable_green" "connector_green:xnet:connector_green" "netcable_routing:xnet:netcable_routing" "connector_routing:xnet:connector_routing" "advanced_connector_red:xnet:advanced_connector_red" "advanced_connector_yellow:xnet:advanced_connector_yellow" "advanced_connector_green:xnet:advanced_connector_green" "advanced_connector_routing:xnet:advanced_connector_routing" "router:xnet:router" "wireless_router:xnet:wireless_router" "antenna:xnet:antenna" "antenna_base:xnet:antenna_base" "antenna_dish:xnet:antenna_dish" "facade:xnet:facade" "redstone_proxy:xnet:redstone_proxy" "redstone_proxy_upd:xnet:redstone_proxy_upd"; do
    table=${spec%%:*}
    item=${spec#*:}
    ctl command "clear @s" >/dev/null
    ctl command "loot give @s loot xnet:blocks/$table" >/dev/null || fail "the $table loot table failed"
    ctl wait 3
    [ "$(item_count "$item")" -ge 1 ] || fail "the $table loot table dropped no $item"
done
echo "  24/24 loot tables drop their item"

echo "== E: one package — the .hmod carries the content and the code =="
[ ! -e "$PORT/xnet.hnmod" ] || fail "the retired .hnmod is still in the port"
# An explicit precondition, not a python traceback: the delivered package must
# be at the port root (the hosted workflow builds it in-workflow when the
# branch carries none, detected from this line).
[ -f "$PORT/xnet.hmod" ] || fail "missing the package $PORT/xnet.hmod (the hosted workflow builds it: cargo horizon-mod build)"
python3 - "$PORT/xnet.hmod" "$PORT/src/runtime.rs" <<'PY'
import hashlib
import sys
import zipfile

package, source = sys.argv[1], sys.argv[2]
required = (
    "horizon-mod.toml",
    "Cargo.toml",
    "src/lib.rs",
    "src/network.rs",
    "src/runtime.rs",
    "assets/xnet/blockstates/controller.json",
    "data/xnet/horizon/block/controller.json",
    "data/xnet/tags/item/cables.json",
    "data/xnet/tags/item/connectors.json",
    "data/c/tags/item/dyes/blue.json",
    "data/c/tags/item/chests.json",
    "data/c/tags/item/ingots/gold.json",
    "data/c/tags/item/ingots/iron.json",
    "data/c/tags/item/nuggets/gold.json",
    "data/xnet/horizon/item/connector_blue.json",
    "data/xnet/horizon/item/netcable_blue.json",
)
with zipfile.ZipFile(package) as archive:
    names = archive.namelist()
    missing = [name for name in required if name not in names]
    if missing:
        raise SystemExit(f"  FAIL: {package} does not carry {', '.join(missing)}")
    packed = hashlib.sha256(archive.read("src/runtime.rs")).hexdigest()
on_disk = hashlib.sha256(open(source, "rb").read()).hexdigest()
if packed != on_disk:
    raise SystemExit(f"  FAIL: the packaged runtime.rs is {packed}, the source {on_disk}")
print(f"  {package}: {len(names)} entries, src/runtime.rs sha256 {packed}")
PY

if [ "$PARENT_OK" = 1 ]; then
    recipe_claim="every carried recipe crafted with its declared id and count and its ingredients consumed, the controller included in the two-package game (rftoolsbase content as the second --dev-mod) crafting x1 from rftoolsbase:machine_frame with every ingredient consumed to zero while a stone centre and a stick crafted nothing"
else
    recipe_claim="every self-contained carried recipe crafted with its declared id and count and its ingredients consumed (the controller, router, wireless router and redstone proxy recipes need the parent's rftoolsbase:machine_frame, absent here, and were skipped)"
fi
echo "PASS: an item channel moved 20 stone through a cable run from one connector to the other at the jar's default one item per 10 ticks, /xnet speed 40 slowed it to one per 40 ticks, a whitelist and a blacklist filter each decided what it took, the higher-priority inserter took the items and the lower one only after the priorities changed, stack mode moved a whole slot in one operation where single moves one, count mode 16 moved sixteen an operation, a stock of 5 capped the destination and a keep of 5 held the source, round robin used both inserters while priority filled one, an unknown stack mode was refused, the controller's buffer dropped by exactly one FE a tick plus two FE a paid operation over a tick-stamped window at one enabled channel, stopped at zero with the source keeping its stone and resumed after a 500 FE charge through its energy capability, the channel and its stack and distribution modes survived a relaunch, an energy channel moved exactly 100 FE per paid tick from a charged flux storage to an empty one (source lost equals sink gained, the controller buffer dropping only its 1+2 FE per tick), stopped at a drained source and resumed on a capability recharge while an extractor on a charged receive-only controller moved nothing, a fluid channel moved exactly 1000 mB per paid operation (one every 20 ticks at the default speed) from a seeded industrialforegoing rancher tank to an empty one (source lost equals sink gained, an 88 FE window paying exactly 80 channel ticks plus 4 operations), stopped at a drained 250 mB source and resumed exactly on reseeding, a logic channel drove its sink to the configured redstoneOut 7 parsed from the reader cable with the source at level 12 over a gt 5 sensor (the buffer dropping only 1 FE a tick and the paid-operation counter unmoved), fell to 0 below threshold and resumed on restore, an advanced connector extractor at the 5-tick floor moved exactly 20 stone in a 100-tick window where the normal connector at its 10-tick floor moved exactly 10 (a request for 5 on the normal side clamped to 10 in its readout), and its own FE buffer held exactly 500000/500000 FE with an overcharge refused, red and blue networks whose cables touch each other stayed separate (each controller inheriting its own colour, exactly 10 stone moved in each colour's own sink and none across), yellow touching blue and green touching red did the same with exact windows and distinct colour info lines while a routing run inherited only colour routing on its own positions, an advanced yellow extractor touching blue moved exactly 20 stone in 20 paid operations at the 5-tick floor with its buffer holding exactly 500000/500000 FE and an advanced routing run inheriting only colour routing, a router publishing blue bridged a routing channel to exactly 10 stone into the blue sink with none to red and switching the published colour moved the next window exactly to red, and blue published wirelessly with tier-1 antennas and no wired path did the same exactly with the switch following to red, and the wireless router's own FE buffer funded that publication (an empty buffer moved nothing while a charged one moved exactly 10, the buffer reading 120/100000 FE after a 120 FE charge), a facaded cable still routed exactly 10 in its colour and a redstone proxy set to level 7 lit its lamp exactly while a stone differential stayed dark and clearing it darkened the lamp, the controller screen listed its configured channel kind in slot 0 and one click cycled it to energy with the menu redrawn and the readout changed exactly, the connector screen listed its six sides by arm state and one click toggled the west arm with redraw and readout changed exactly and back, a network with no controller / a controller that touches only a cable / a full destination moved nothing and lost nothing, the three carried items gave and read back while the two cable blocks refused an item id and an unknown id was refused, the controller item placed its block, the item, block and vanilla tags matched what they list with dirt negatives, $recipe_claim, the blue items placed their connector and cable blocks where a plain paper item placed nothing, every loot table dropped the item it declares, and the one delivered .hmod carried the content and the code together, with the packaged runtime.rs byte-identical to its source, and the connector name set by command read back exactly, cleared, and kept across the relaunch while a second connector stayed unnamed, an advanced connector carried exactly 100000 FE a paid energy tick from a herculean flux storage where the normal connector's clamped request carried 10000, and its fluid side moved exactly 5000 mB in one operation where the normal connector's clamped request moved 1000, a fresh fluid channel distributed round robin by default (four paid operations split exactly 2000/2000 mB across two sinks where priority filled one with all 4000), and /xnet speed 40 halved its extractor's due operations (one operation in the 44 FE window where the default pays two), a fluid filter naming the source's fluid kept the channel moving while a filter for a fluid it did not hold moved exactly 0 mB in a window that still paid its operations, minmax 5000 on an 8,000 mB extractor kept exactly 5000 mB, and minmax 500 on both inserters stocked each sink to exactly 500 mB, an advanced item extractor reached its entry side (10 emerald moved from a furnace's top face, exactly 0 diamond from the refused bottom face) where the same entry on a normal connector reached the opposite face (10 diamond, 0 emerald), an energy-mode logic sensor over a flux storage holding 1000 FE drove its DIRECT output to the configured 7 parsed from the reader cable, dropped it to 0 with the threshold above the stored amount, and resumed on restore, a logic channel's red sensor set only its own colour bit so a DIRECT output on input1 red drove the configured 7 parsed from the reader cable while INVERTED drove 0 on the same sensor state and an input on an unset colour drove 0, the two-input filters answered from both bits (AND 0 with the second channel unset and OR 7; with both set AND 7 and XOR 0), a latch held its 7 across the falling edge and flipped back on the second rising edge, a counter of 2 moved one stone on every second rising edge (none after one, one after two, one after three, two after four), a timer moved about twice the stone at holder 5 than at holder 10 in the same window, and an impulse held the output 7 after its input fell until its duration ran out while the same fall without impulse dropped at once, an item channel's extract cursor started FIRST at slot 0 on every operation (the second source slot stayed untouched) while ORDER alternated so both slots drained, and RND over twenty operations drained both, each counted from the destination chest)"
