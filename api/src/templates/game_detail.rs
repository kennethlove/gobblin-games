use shared::{DisplayGame, GameStatus};

/// Determine the phase label and class from game state and messages.
pub fn current_broadcast_phase(
    game: &DisplayGame,
    messages: &[shared::messages::GameMessage],
    cfg: &world::config::GameConfig,
) -> (&'static str, &'static str) {
    use world::config::DaySlot;
    match game.status {
        GameStatus::Finished => ("finished", "FINISHED"),
        GameStatus::NotStarted => ("day", "STAGING"),
        GameStatus::InProgress => {
            if let Some(last) = messages.last() {
                // Hour-label badge (00–22) with the configured day/night
                // band class used for styling.
                let class = match cfg.day_slot(last.phase) {
                    DaySlot::Dawn => "dawn",
                    DaySlot::Day => "day",
                    DaySlot::Dusk => "dusk",
                    DaySlot::Night => "night",
                };
                let label: &'static str = match last.phase.hour() {
                    0 => "00",
                    2 => "02",
                    4 => "04",
                    6 => "06",
                    8 => "08",
                    10 => "10",
                    12 => "12",
                    14 => "14",
                    16 => "16",
                    18 => "18",
                    20 => "20",
                    _ => "22",
                };
                (class, label)
            } else {
                ("day", "06")
            }
        }
    }
}

fn message_archetype(payload: &shared::messages::MessagePayload) -> &'static str {
    use shared::messages::MessageKind::*;
    match payload.kind() {
        CharacterKilled => "death",
        Combat | CombatBeat | CombatRoundStart | CombatJoined | CombatEnded | CharacterAttacked
        | CharacterWounded | TrapSet | TrapTriggered => "action",
        AllianceFormed | AllianceProposed | AllianceDissolved | BetrayalTriggered
        | TrustShockBreak => "commentary",
        CharacterMoved | CharacterHidden | AreaClosed | AreaEvent => "commentary",
        ItemFound | ItemUsed | ItemDropped | PatronGift => "event",
        CharacterRested | CharacterStarved | CharacterDehydrated | SanityBreak
        | HungerBandChanged | ThirstBandChanged | StaminaBandChanged | ShelterSought | Foraged
        | Drank | Ate | CharacterSlept | CharacterWoke | CycleStart | CycleEnd | PhaseStarted
        | PhaseEnded | GameEnded | Generic | CharacterBledOut | WoundInfected | WoundHealed
        | WoundInflicted | WoundBled | WoundTreated | WoundAmputated | ConditionAcquired
        | ConditionResolved | CharacterDesperate => "commentary",
        TraumaAcquired | TraumaReinforced | TraumaEscalated | TraumaFlashback | TraumaAvoidance
        | TraumaObserved | TraumaForgotten | TraumaHabituated => "commentary",
        PhobiaAcquired | PhobiaTriggered | PhobiaEscalated | PhobiaHabituated | PhobiaObserved
        | PhobiaForgotten => "commentary",
        FixationAcquired | FixationEscalated | FixationFired | FixationConsummated
        | FixationThwarted | FixationFaded => "commentary",
        AfflictionAcquired | AfflictionProgressed | AfflictionHealed | AfflictionCascaded
        | SubstanceUsed | AddictionAcquired | AddictionReinforced | AddictionEscalated
        | AddictionResisted | AddictionRelapse | AddictionCraving | AddictionObserved
        | AddictionForgotten | AddictionHabituated => "commentary",
        CharacterTrapped
        | Struggling
        | TrappedEscaped
        | CharacterDiedWhileTrapped
        | RescueAttempted
        | PartialRescueProgress => "event",
        SleepIncident => "commentary",
        DaySummary => "summary",
    }
}

/// Narrative sprite for a log card — replaces the old inline emoji in
/// message content. `None` = the card renders text-only.
fn narrative_icon(payload: &shared::messages::MessagePayload) -> Option<&'static str> {
    use shared::messages::{AreaEventKind, MessageKind::*};
    if let shared::messages::MessagePayload::AreaEvent { kind, .. } = payload {
        return Some(match kind {
            AreaEventKind::Fire => "burned",
            AreaEventKind::Flood => "drowning",
            AreaEventKind::Earthquake | AreaEventKind::Hazard => "falling_rocks",
            AreaEventKind::Storm => "electrocuted",
            AreaEventKind::Other => return None,
        });
    }
    Some(match payload.kind() {
        CharacterKilled => "dead",
        CharacterBledOut => "recently_dead",
        Combat | CombatBeat | CombatRoundStart | CombatJoined | CombatEnded | CharacterAttacked
        | CharacterWounded | TrapSet | TrapTriggered => "pointy_sword",
        CharacterStarved => "starving",
        CharacterDehydrated => "dehydrated",
        Foraged | Ate => "trail_mix",
        WoundInflicted | WoundBled | WoundAmputated => "wounded",
        WoundInfected => "infection",
        WoundHealed | WoundTreated | ConditionResolved | AfflictionHealed => "health_potion",
        AllianceFormed => "hearts",
        BetrayalTriggered => "switchblade",
        _ => return None,
    })
}

fn archetype_label(archetype: &str) -> &'static str {
    match archetype {
        "action" => "ACTION",
        "death" => "ELIMINATED",
        "event" => "ARENA EVENT",
        "commentary" => "ANALYSIS",
        "summary" => "DAY SUMMARY",
        _ => "EVENT",
    }
}

fn message_kind_label(payload: &shared::messages::MessagePayload) -> &'static str {
    use shared::messages::MessageKind::*;
    match payload.kind() {
        CharacterKilled => "Death",
        Combat | CharacterAttacked | CharacterWounded | TrapSet | TrapTriggered => "Combat",
        CombatBeat | CombatRoundStart | CombatJoined | CombatEnded => "Combat",
        AllianceFormed | AllianceProposed | AllianceDissolved | BetrayalTriggered
        | TrustShockBreak => "Alliance",
        CharacterMoved | CharacterHidden | AreaClosed => "Movement",
        AreaEvent => "Hazard",
        ItemFound | ItemUsed | ItemDropped => "Item",
        PatronGift => "Patron",
        CharacterRested | CharacterStarved | CharacterDehydrated | SanityBreak
        | HungerBandChanged | ThirstBandChanged | StaminaBandChanged | ShelterSought | Foraged
        | Drank | Ate | CharacterSlept | CharacterWoke | CycleStart | CycleEnd | PhaseStarted
        | PhaseEnded | GameEnded | Generic | CharacterBledOut | WoundInfected | WoundHealed
        | WoundInflicted | WoundBled | WoundTreated | WoundAmputated | ConditionAcquired
        | ConditionResolved | CharacterDesperate => "Wound",
        TraumaAcquired | TraumaReinforced | TraumaEscalated | TraumaFlashback | TraumaAvoidance
        | TraumaObserved | TraumaForgotten | TraumaHabituated => "Trauma",
        PhobiaAcquired | PhobiaTriggered | PhobiaEscalated | PhobiaHabituated | PhobiaObserved
        | PhobiaForgotten => "Fear",
        FixationAcquired | FixationEscalated | FixationFired | FixationConsummated
        | FixationThwarted | FixationFaded => "Fixation",
        AfflictionAcquired | AfflictionProgressed | AfflictionHealed | AfflictionCascaded
        | SubstanceUsed | AddictionAcquired | AddictionReinforced | AddictionEscalated
        | AddictionResisted | AddictionRelapse | AddictionCraving | AddictionObserved
        | AddictionForgotten | AddictionHabituated => "Health",
        CharacterTrapped
        | Struggling
        | TrappedEscaped
        | CharacterDiedWhileTrapped
        | RescueAttempted
        | PartialRescueProgress => "Trapped",
        SleepIncident => "Sleep",
        DaySummary => "Summary",
    }
}

fn kind_color(payload: &shared::messages::MessagePayload) -> &'static str {
    use shared::messages::MessageKind::*;
    match payload.kind() {
        CharacterKilled => "danger",
        Combat | CombatBeat | CombatRoundStart | CombatJoined | CombatEnded | CharacterAttacked
        | CharacterWounded | TrapSet | TrapTriggered => "waiting",
        AllianceFormed | AllianceProposed | AllianceDissolved | BetrayalTriggered
        | TrustShockBreak => "info",
        CharacterMoved | CharacterHidden | AreaClosed => "accent",
        AreaEvent => "danger",
        ItemFound | ItemUsed | ItemDropped | PatronGift => "gold",
        CharacterRested | CharacterStarved | CharacterDehydrated | SanityBreak
        | HungerBandChanged | ThirstBandChanged | StaminaBandChanged | ShelterSought | Foraged
        | Drank | Ate | CharacterSlept | CharacterWoke | CycleStart | CycleEnd | PhaseStarted
        | PhaseEnded | GameEnded | Generic | CharacterBledOut | WoundInfected | WoundHealed
        | WoundInflicted | WoundBled | WoundTreated | WoundAmputated | ConditionAcquired
        | ConditionResolved | CharacterDesperate => "danger",
        TraumaAcquired | TraumaReinforced | TraumaEscalated | TraumaFlashback | TraumaAvoidance
        | TraumaObserved | TraumaForgotten | TraumaHabituated => "purple",
        PhobiaAcquired | PhobiaTriggered | PhobiaEscalated | PhobiaHabituated | PhobiaObserved
        | PhobiaForgotten => "purple",
        FixationAcquired | FixationEscalated | FixationFired | FixationConsummated
        | FixationThwarted | FixationFaded => "purple",
        AfflictionAcquired | AfflictionProgressed | AfflictionHealed | AfflictionCascaded
        | SubstanceUsed | AddictionAcquired | AddictionReinforced | AddictionEscalated
        | AddictionResisted | AddictionRelapse | AddictionCraving | AddictionObserved
        | AddictionForgotten | AddictionHabituated => "warning",
        CharacterTrapped
        | Struggling
        | TrappedEscaped
        | CharacterDiedWhileTrapped
        | RescueAttempted
        | PartialRescueProgress => "warning",
        SleepIncident => "info",
        DaySummary => "muted",
    }
}

fn hunger_label(hunger: u8) -> &'static str {
    match hunger {
        0 => "Sated",
        1 => "Hungry",
        _ => "Starving",
    }
}

fn hunger_color(hunger: u8) -> &'static str {
    match hunger {
        0 => "var(--running)",
        1 => "var(--waiting)",
        _ => "var(--danger)",
    }
}

fn thirst_label(thirst: u8) -> &'static str {
    match thirst {
        0 => "Hydrated",
        1 => "Thirsty",
        _ => "Dehydrated",
    }
}

fn thirst_color(thirst: u8) -> &'static str {
    match thirst {
        0 => "var(--running)",
        1 => "var(--waiting)",
        _ => "var(--danger)",
    }
}

fn stamina_label(stamina: u32, max_stamina: u32) -> &'static str {
    if max_stamina == 0 {
        return "Unknown";
    }
    let ratio = stamina as f64 / max_stamina as f64;
    if ratio > 0.66 {
        "Fresh"
    } else if ratio > 0.33 {
        "Winded"
    } else {
        "Exhausted"
    }
}

fn stamina_color(stamina: u32, max_stamina: u32) -> &'static str {
    if max_stamina == 0 {
        return "band-none";
    }
    let ratio = stamina as f64 / max_stamina as f64;
    if ratio > 0.66 {
        "band-good"
    } else if ratio > 0.33 {
        "band-warn"
    } else {
        "band-danger"
    }
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Rich card for the compiled end-of-day digest: rollup header plus a
/// collapsible per-goblin table. Markup lives in
/// `templates/day_summary_card.html` (Tera autoescapes names/values).
pub fn render_day_summary_card(msg: &shared::messages::GameMessage) -> String {
    let shared::messages::MessagePayload::DaySummary {
        day,
        rollup,
        goblins,
    } = &msg.payload
    else {
        // Dispatch only happens on the DaySummary variant; fall back to the
        // plain card if that ever changes.
        return render_plain_event_card(msg);
    };

    let mut ctx = tera::Context::new();
    ctx.insert("day", day);
    ctx.insert("fallen", &rollup.fallen);
    ctx.insert("survivors", &rollup.survivors);
    ctx.insert("deaths", &rollup.deaths);
    ctx.insert("formed", &rollup.alliances_formed);
    ctx.insert("dissolved", &rollup.alliances_dissolved);
    ctx.insert("betrays", &rollup.betrayals);
    ctx.insert("found", &rollup.items_found);
    ctx.insert("used", &rollup.items_used);
    ctx.insert(
        "leaders",
        &rollup
            .kill_leaders
            .iter()
            .map(|l| serde_json::json!({ "name": l.character.name, "kills": l.kills }))
            .collect::<Vec<_>>(),
    );
    ctx.insert(
        "goblins",
        &goblins
            .iter()
            .map(|g| {
                serde_json::json!({
                    "name": g.character.name,
                    "team": g.team,
                    "kills": g.kills,
                    "wounds": g.wounds_taken,
                    "found": g.items_found,
                    "used": g.items_used,
                    "alliances": g.alliance_changes,
                    "state": if g.alive {
                        format!("{} hp", g.blood)
                    } else {
                        "fallen".to_string()
                    },
                })
            })
            .collect::<Vec<_>>(),
    );

    crate::templates::tera_engine::render("day_summary_card.html", &ctx)
}

pub fn render_event_card(msg: &shared::messages::GameMessage) -> String {
    if let shared::messages::MessagePayload::DaySummary { .. } = &msg.payload {
        return render_day_summary_card(msg);
    }
    render_plain_event_card(msg)
}

fn render_plain_event_card(msg: &shared::messages::GameMessage) -> String {
    let archetype = message_archetype(&msg.payload);
    let badge = archetype_label(archetype);
    let kind = message_kind_label(&msg.payload);
    let color = kind_color(&msg.payload);
    // Display = the hour ("12"), same D-hour-T form as fight_ts. The old
    // `format!("{:?}", ...).to_uppercase()` produced "D2 PHASE(12) T50".
    let ts = format!("D{} {} T{}", msg.game_day, msg.phase, msg.tick);

    let mut ctx = tera::Context::new();
    ctx.insert("archetype", archetype);
    ctx.insert("badge", badge);
    ctx.insert("kind", kind);
    ctx.insert("color", color);
    ctx.insert("icon", &narrative_icon(&msg.payload));
    ctx.insert("ts", &ts);
    // Tera autoescapes .html; content passes raw (was html_escape()).
    ctx.insert("content", &msg.content);
    crate::templates::tera_engine::render("event_card.html", &ctx)
}

/// Render a whole message slice for the timeline: contiguous runs of
/// combat messages (`CombatBeat` / `CombatEnded` / `CombatJoined`; `CombatRoundStart` is
/// server-log-only and never reaches persisted timelines) collapse into one
/// grouped fight card keyed by `combat_id` — joins stay inside the fight
/// they join — everything else renders as a
/// plain event card. Beats carry `round`/`order`/`significant`, so the
/// grouped card is also the replay surface — the persisted beat stream is
/// the full fight, round by round (§10). Significance down-ranking: significant
/// beats (kills, cower, verdicts, fled, equipment breaks) render as full
/// narrative lines; ordinary swings/misses collapse into a compact muted
/// list per round.
/// "D2 12 T50" header timestamp for a fight (from its first beat).
fn fight_ts(beats: &[&shared::messages::GameMessage]) -> String {
    beats
        .first()
        .map(|m| {
            // Phase's Display is the hour ("12"); its Debug is "Phase(12)".
            format!("D{} {} T{}", m.game_day, m.phase, m.tick)
        })
        .unwrap_or_default()
}

/// "A vs B" from the fight's first beat; falls back to the join sides
/// (a join-only fragment whose beats landed in another group) and then to
/// the result line when all else fails.
fn fight_title(
    beats: &[&shared::messages::GameMessage],
    joins: &[&shared::messages::GameMessage],
    result: Option<(&String, &shared::combat_beat::CombatResult)>,
) -> String {
    use shared::combat_beat::CombatResult;
    use shared::messages::MessagePayload;

    let combatants = match beats.first().map(|m| &m.payload) {
        Some(MessagePayload::CombatBeat(first)) => match &first.target {
            Some(t) => format!("{} vs {}", first.actor.name, t.name),
            None => first.actor.name.clone(),
        },
        _ => {
            let side1 = joins.iter().find_map(|m| match &m.payload {
                MessagePayload::CombatJoined {
                    side, character, ..
                } if side == "side-1" => Some(character.name.clone()),
                _ => None,
            });
            let side2 = joins.iter().find_map(|m| match &m.payload {
                MessagePayload::CombatJoined {
                    side, character, ..
                } if side == "side-2" => Some(character.name.clone()),
                _ => None,
            });
            match (side1, side2) {
                (Some(a), Some(b)) => format!("{a} vs {b}"),
                _ => "Combat".to_string(),
            }
        }
    };
    if combatants == "Combat" {
        match result.map(|(_, r)| r) {
            Some(CombatResult::Victory { victors }) => join_names(victors, "win", "wins"),
            Some(CombatResult::Draw) | None => combatants,
        }
    } else {
        combatants
    }
}

/// Header/verdict result line (plain text; templates escape it).
fn fight_result_text(result: Option<(&String, &shared::combat_beat::CombatResult)>) -> String {
    use shared::combat_beat::CombatResult;

    match result.map(|(_, r)| r) {
        Some(CombatResult::Victory { victors }) => {
            format!("{} the fight", join_names(victors, "win", "wins"))
        }
        Some(CombatResult::Draw) => "A draw — they each break off".to_string(),
        None => "fight in progress…".to_string(),
    }
}

/// One contiguous run of combat payloads (beats, joins, the closing
/// result) delimited the way the event stream renders it: any non-combat
/// message ends the run. Shared by the timeline card and the dedicated
/// replay view (vt9).
pub struct FightGroup<'a> {
    /// Index of the run's first combat message — its placement in the stream.
    pub start: usize,
    /// Index just past the run's last combat message (exclusive).
    pub end: usize,
    pub beats: Vec<&'a shared::messages::GameMessage>,
    pub joins: Vec<&'a shared::messages::GameMessage>,
    pub result: Option<(&'a String, &'a shared::combat_beat::CombatResult)>,
}

/// Split a message stream into fight groups (combat runs) in stream order.
pub fn group_fights(msgs: &[shared::messages::GameMessage]) -> Vec<FightGroup<'_>> {
    use shared::messages::MessagePayload;

    let mut groups: Vec<FightGroup<'_>> = Vec::new();
    let mut beats: Vec<&shared::messages::GameMessage> = Vec::new();
    let mut joins: Vec<&shared::messages::GameMessage> = Vec::new();
    let mut result: Option<(&String, &shared::combat_beat::CombatResult)> = None;
    let mut start = 0usize;

    for (i, msg) in msgs.iter().enumerate() {
        match &msg.payload {
            MessagePayload::CombatBeat(_)
            | MessagePayload::CombatJoined { .. }
            | MessagePayload::CombatEnded { .. } => {
                if beats.is_empty() && joins.is_empty() && result.is_none() {
                    start = i;
                }
                match &msg.payload {
                    MessagePayload::CombatBeat(_) => beats.push(msg),
                    MessagePayload::CombatJoined { .. } => joins.push(msg),
                    MessagePayload::CombatEnded {
                        combat_id,
                        result: r,
                        ..
                    } => result = Some((combat_id, r)),
                    _ => unreachable!(),
                }
            }
            MessagePayload::CombatRoundStart { .. } => {
                // Server-log-only pass-through: never starts a run, never
                // flushes — mirrors the old render_event_cards arm.
            }
            _ => {
                if !beats.is_empty() || !joins.is_empty() || result.is_some() {
                    groups.push(FightGroup {
                        start,
                        end: i,
                        beats: std::mem::take(&mut beats),
                        joins: std::mem::take(&mut joins),
                        result: result.take(),
                    });
                }
            }
        }
    }
    if !beats.is_empty() || !joins.is_empty() || result.is_some() {
        groups.push(FightGroup {
            start,
            end: msgs.len(),
            beats,
            joins,
            result,
        });
    }
    groups
}

/// Merge the runs of one fight: deaths, wounds, flee narration and hazard
/// events all split the stream, and one fight must yield one row. Runs merge
/// when they share a combatant (or carry no combatants of their own — a lone
/// closing result). The gap's outcome messages feed the merged row's outcome
/// lines; anything else in the gap keeps its own row.
fn merge_fight_groups(
    msgs: &[shared::messages::GameMessage],
) -> Vec<(
    FightGroup<'_>,
    Vec<usize>,
    std::collections::BTreeSet<String>,
)> {
    let mut merged: Vec<(
        FightGroup<'_>,
        Vec<usize>,
        std::collections::BTreeSet<String>,
    )> = Vec::new();
    for g in group_fights(msgs) {
        let parts = fight_participants(&g);
        let merge = match merged.last() {
            Some((prev, _, prev_parts)) if prev.end <= g.start => {
                parts.is_empty() || prev_parts.is_empty() || !prev_parts.is_disjoint(&parts)
            }
            _ => false,
        };
        if merge {
            let (prev, gap, prev_parts) = merged.last_mut().expect("checked above");
            gap.extend(prev.end..g.start);
            prev.end = g.end;
            prev.beats.extend(g.beats);
            prev.joins.extend(g.joins);
            if prev.result.is_none() {
                prev.result = g.result;
            }
            prev_parts.extend(parts);
        } else {
            merged.push((g, Vec::new(), parts));
        }
    }
    merged
}

/// One row per fight for the combat section: the time span first, then every
/// fighter's avatar and name — winners bold, the dead grayed.
pub fn render_combat_rows(
    msgs: &[shared::messages::GameMessage],
    avatars: &std::collections::HashMap<String, String>,
) -> String {
    use shared::messages::MessagePayload;
    use std::collections::HashSet;

    let mut html = String::new();
    for (g, _, _) in merge_fight_groups(msgs) {
        // Sides: joiners carry their side; a fighter without a join rides its
        // first beat's role — actor seeds side-1, target seeds side-2.
        let mut side1: Vec<(String, String)> = Vec::new();
        let mut side2: Vec<(String, String)> = Vec::new();
        let mut placed: HashSet<String> = HashSet::new();
        fn place(
            side: &mut Vec<(String, String)>,
            placed: &mut HashSet<String>,
            c: &shared::messages::CharacterRef,
        ) {
            let id = c.identifier.to_string();
            if placed.insert(id.clone()) {
                side.push((id, c.name.clone()));
            }
        }
        for m in &g.joins {
            if let MessagePayload::CombatJoined {
                side, character, ..
            } = &m.payload
            {
                if side == "side-1" {
                    place(&mut side1, &mut placed, character);
                } else {
                    place(&mut side2, &mut placed, character);
                }
            }
        }
        for m in &g.beats {
            if let MessagePayload::CombatBeat(b) = &m.payload {
                if !placed.contains(&b.actor.identifier.to_string()) {
                    place(&mut side1, &mut placed, &b.actor);
                }
                if let Some(t) = &b.target
                    && !placed.contains(&t.identifier.to_string())
                {
                    place(&mut side2, &mut placed, t);
                }
            }
        }
        let fighters: Vec<&(String, String)> = side1.iter().chain(side2.iter()).collect();
        if fighters.is_empty() {
            continue;
        }
        // Winners from the result; the dead from the kills inside the merged
        // span plus the outcome messages trailing it.
        let mut winners: HashSet<String> = HashSet::new();
        if let Some((_, shared::combat_beat::CombatResult::Victory { victors })) = g.result {
            for v in victors {
                winners.insert(v.identifier.to_string());
            }
        }
        let mut dead: HashSet<String> = HashSet::new();
        let span_end = g.end.min(msgs.len());
        let mut w = g.start;
        while w < span_end || (w < msgs.len() && is_fight_outcome(&msgs[w])) {
            if let MessagePayload::CharacterKilled { victim, .. } = &msgs[w].payload {
                dead.insert(victim.identifier.to_string());
            }
            w += 1;
        }
        let pad = |s: String| {
            if s.len() < 2 { format!("0{s}") } else { s }
        };
        let first = pad(msgs[g.start].phase.to_string());
        let last = pad(msgs[span_end - 1].phase.to_string());
        let time = if first == last {
            first
        } else {
            format!("{first}–{last}")
        };

        // Whole-fight verdict, only when the fight actually concluded.
        let outcome = g.result.map(|_| fight_result_text(g.result));

        html.push_str("<div class=\"combat-row\">");
        html.push_str(&format!("<span class=\"combat-time\">{time}</span>"));
        html.push_str("<span class=\"combat-fighters\">");
        let fighter_html = |(id, name): &(String, String)| -> String {
            let src = avatars
                .get(id)
                .cloned()
                .unwrap_or_else(|| crate::storage::goblin_avatar_url(id));
            let mut class = String::from("combat-fighter");
            if winners.contains(id) {
                class.push_str(" is-winner");
            }
            if dead.contains(id) {
                class.push_str(" is-dead");
            }
            format!(
                "<span class=\"{class}\"><img class=\"combat-avatar\" src=\"{src}\" alt=\"\">{name}</span>"
            )
        };
        if side2.is_empty() {
            for f in &side1 {
                html.push_str(&fighter_html(f));
            }
        } else {
            html.push_str("<span class=\"combat-side\">");
            for f in &side1 {
                html.push_str(&fighter_html(f));
            }
            html.push_str("</span><span class=\"combat-vs\">vs</span><span class=\"combat-side\">");
            for f in &side2 {
                html.push_str(&fighter_html(f));
            }
            html.push_str("</span>");
        }
        html.push_str("</span>");
        if let Some(o) = outcome {
            html.push_str(&format!("<span class=\"combat-outcome\">{o}</span>"));
        }
        html.push_str("</div>");
    }
    html
}

/// Fight sections for the dedicated replay view (vt9): nav facts plus the
/// full card with EVERY round open — the timeline down-ranks, replay inspects.
pub fn replay_sections(msgs: &[shared::messages::GameMessage]) -> Vec<serde_json::Value> {
    group_fights(msgs)
        .iter()
        .enumerate()
        .map(|(i, g)| {
            let anchor = format!("f{}", i + 1);
            let mut rounds: Vec<u32> = g
                .beats
                .iter()
                .filter_map(|m| match &m.payload {
                    shared::messages::MessagePayload::CombatBeat(b) => Some(b.round),
                    _ => None,
                })
                .collect();
            rounds.sort_unstable();
            rounds.dedup();
            serde_json::json!({
                "id": anchor,
                "title": fight_title(&g.beats, &g.joins, g.result),
                "result_short": fight_result_text(g.result),
                "ts": fight_ts(&g.beats),
                "rounds": rounds,
                "card": render_combat_card(&g.beats, &g.joins, g.result, &anchor, true),
            })
        })
        .collect()
}

pub fn render_event_cards(msgs: &[shared::messages::GameMessage]) -> String {
    use shared::messages::MessagePayload;

    let groups = group_fights(msgs);
    let mut html = String::new();
    let mut gi = 0usize;
    for (i, msg) in msgs.iter().enumerate() {
        if gi < groups.len() && groups[gi].start == i {
            let g = &groups[gi];
            html.push_str(&render_combat_card(&g.beats, &g.joins, g.result, "", false));
            gi += 1;
            continue;
        }
        match &msg.payload {
            MessagePayload::CombatBeat(_)
            | MessagePayload::CombatJoined { .. }
            | MessagePayload::CombatEnded { .. }
            | MessagePayload::CombatRoundStart { .. } => continue,
            _ => html.push_str(&render_event_card(msg)),
        }
    }
    html
}

/// Play-page event list: messages plus announcer commentary interleaved by
/// (day, period). Each period's messages render first (fight grouping
/// intact), then that period's commentary.
///
/// WHY: commentary used to be appended after the whole log unfiltered, so a
/// day/period-filtered view still showed other days' lines, and the all-days
/// view read out of order (dfp).
pub fn render_timeline_cards(
    msgs: &[shared::messages::GameMessage],
    segs: &[announcers::CommentarySegment],
) -> String {
    use std::collections::BTreeSet;

    // Input is sorted by (day, period, ...), so equal keys are contiguous.
    let mut runs: Vec<((u32, String), Vec<shared::messages::GameMessage>)> = Vec::new();
    for m in msgs {
        let key = (m.game_day, m.phase.to_string());
        match runs.last_mut() {
            Some((k, run)) if *k == key => run.push(m.clone()),
            _ => runs.push((key, vec![m.clone()])),
        }
    }
    let seg_key = |s: &announcers::CommentarySegment| (s.day, s.phase.clone());

    // Commentaries are one per (day, period); SQL orders them by day, phase.
    let mut segs_by_key: std::collections::BTreeMap<(u32, String), &announcers::CommentarySegment> =
        std::collections::BTreeMap::new();
    for s in segs {
        segs_by_key.insert(seg_key(s), s);
    }

    let keys: BTreeSet<(u32, String)> = runs
        .iter()
        .map(|(k, _)| k.clone())
        .chain(segs_by_key.keys().cloned())
        .collect();

    let mut html = String::new();
    let mut run_i = 0usize;
    for key in keys {
        if run_i < runs.len() && runs[run_i].0 == key {
            html.push_str(&render_event_cards(&runs[run_i].1));
            run_i += 1;
        }
        if let Some(seg) = segs_by_key.get(&key) {
            html.push_str(&render_commentary_card(seg));
        }
    }
    html
}

/// "Name" or "A & B" with the right verb form ("X wins" / "X & Y win").
fn join_names(victors: &[shared::messages::CharacterRef], plural: &str, singular: &str) -> String {
    match victors {
        [] => "The fight ends".to_string(),
        [one] => format!("{} {}", one.name, singular),
        many => format!(
            "{} {}",
            many.iter()
                .map(|v| v.name.as_str())
                .collect::<Vec<_>>()
                .join(" & "),
            plural
        ),
    }
}

/// One grouped fight card, rendered through the `combat_card.html` /
/// `combat_round.html` Tera partials (Tera autoescapes `.html`, so names
/// and message content below are plain text — never HTML). All grouping,
/// slicing, and significance decisions stay here in Rust: beats group by
/// round, rounds render inside `<details>` (open when the round carries a
/// significant beat), significant beats prominent and ordinary swings
/// compact — replay = open every round.
fn render_combat_card(
    beats: &[&shared::messages::GameMessage],
    joins: &[&shared::messages::GameMessage],
    result: Option<(&String, &shared::combat_beat::CombatResult)>,
    anchor: &str,
    open_all: bool,
) -> String {
    let ts = fight_ts(beats);
    let title = fight_title(beats, joins, result);
    let result_text = fight_result_text(result);

    // Group beats into rounds (algorithm unchanged; feeds template data).
    let mut rounds: Vec<(
        u32,
        Vec<(
            &shared::messages::GameMessage,
            &shared::combat_beat::CombatBeat,
        )>,
    )> = Vec::new();
    for msg in beats {
        if let shared::messages::MessagePayload::CombatBeat(beat) = &msg.payload {
            match rounds.last_mut() {
                Some((n, list)) if *n == beat.round => list.push((msg, beat)),
                _ => rounds.push((beat.round, vec![(msg, beat)])),
            }
        }
    }

    let rounds_ctx: Vec<serde_json::Value> = rounds
        .iter()
        .map(|(round_no, list)| {
            let mut significant = Vec::new();
            let mut ordinary = Vec::new();
            for (msg, beat) in list {
                let (text, prominent) = beat_line(beat, &msg.content);
                let entry = serde_json::json!({ "text": text, "prominent": prominent });
                if beat.significant {
                    significant.push(entry);
                } else {
                    ordinary.push(entry);
                }
            }
            serde_json::json!({
                "number": round_no,
                "open": open_all || list.iter().any(|(_, b)| b.significant),
                "significant": significant,
                "ordinary": ordinary,
            })
        })
        .collect();

    let mut ctx = tera::Context::new();
    ctx.insert("anchor", anchor);
    ctx.insert("color", "var(--waiting)");
    ctx.insert("ts", &ts);
    ctx.insert("title", &title);
    ctx.insert("result_text", &result_text);
    ctx.insert("rounds", &rounds_ctx);

    // Sides reconstruct from the persisted stream: a fight opens a fresh
    // 1v1 pair (design §4), so the first beat's actor is side-1 and its
    // target side-2; each join declares its own side. Beats carry no side.
    let mut sides: [Vec<String>; 2] = [vec![], vec![]];
    if let Some(shared::messages::MessagePayload::CombatBeat(first)) =
        beats.first().map(|m| &m.payload)
    {
        sides[0].push(first.actor.name.clone());
        if let Some(t) = &first.target {
            sides[1].push(t.name.clone());
        }
    }
    let mut join_lines: Vec<String> = Vec::new();
    for m in joins {
        if let shared::messages::MessagePayload::CombatJoined {
            character, side, ..
        } = &m.payload
        {
            let slot = if side == "side-1" { 0 } else { 1 };
            if !sides[slot].contains(&character.name) {
                sides[slot].push(character.name.clone());
            }
            join_lines.push(format!("{} joins the fight", character.name));
        }
    }
    // WHY: "side-1"/"side-2" is wire jargon, not player language (qy2) —
    // the first chip carries bare names; the second reads "vs" only when
    // there is a first side to be against.
    let second_label = if sides[0].is_empty() { "" } else { "vs" };
    let labels = ["", second_label];
    let sides_ctx: Vec<serde_json::Value> = labels
        .iter()
        .enumerate()
        .filter(|(i, _)| !sides[*i].is_empty())
        .map(|(i, label)| serde_json::json!({ "label": label, "names": sides[i].join(", ") }))
        .collect();
    ctx.insert("sides", &sides_ctx);
    ctx.insert("joins", &join_lines);
    crate::templates::tera_engine::render("combat_card.html", &ctx)
}

/// One beat's narrative line: engine content plus whether it renders
/// prominent (bold). Pure data — no HTML, no escaping (Tera autoescapes).
fn beat_line(beat: &shared::combat_beat::CombatBeat, content: &str) -> (String, bool) {
    use shared::combat_beat::{BeatOutcome, CombatActionKind, SwingOutcome};

    let prominent = match (&beat.action, &beat.outcome) {
        // Engine content already narrates swings; only deaths go bold.
        (
            CombatActionKind::Attack,
            BeatOutcome::Swing {
                outcome:
                    SwingOutcome::Kill { .. }
                    | SwingOutcome::AttackerDied { .. }
                    | SwingOutcome::FumbleDeath { .. }
                    | SwingOutcome::Suicide { .. },
                ..
            },
        ) => true,
        (CombatActionKind::Attack, BeatOutcome::Swing { .. }) => false,
        (CombatActionKind::Flee, BeatOutcome::Fled) => true,
        (CombatActionKind::Cower, BeatOutcome::Cowered) => true,
        (CombatActionKind::CallAlly, _) => true,
        (CombatActionKind::Spare, _) | (CombatActionKind::Execute, _) => true,
        _ => false,
    };
    let text = if content.is_empty() {
        // WHY: the engine pushes CombatBeat events with EMPTY content — the
        // narrative lives in the payload. Derive it here; the old "engine
        // content narrates" assumption left every round body blank.
        use characters::combat_beat::CombatBeatExt;
        // One engine line per visual line: combat_card renders .beat with
        // white-space:pre-line, so the emoji column stacks instead of running
        // on behind mid-sentence " · " joins (qy2).
        beat.to_log_lines().join("\n")
    } else {
        content.to_string()
    };
    (text, prominent)
}

/// Maximum rows the day digest emits before collapsing into one
/// "+N more" tail row — a 100+ message day should read as <=20 rows.
const DIGEST_MAX_ROWS: usize = 20;
/// Lines shown per cluster row (loot / alliances / movement / misc).
const DIGEST_CLUSTER_LINES: usize = 4;
/// Beats quoted per fight row.
const DIGEST_FIGHT_BEATS: usize = 3;

/// One digest row as plain data — Tera escapes every field at render.
/// `avatars` are resolved image URLs (uploaded file or DiceBear fallback).
fn digest_row(
    kind: &str,
    avatars: Vec<String>,
    lead: String,
    lines: Vec<String>,
    more: usize,
) -> serde_json::Value {
    serde_json::json!({
        "kind": kind,
        "avatars": avatars,
        "lead": lead,
        "lines": lines,
        "more": more,
    })
}

/// "Alice", "Alice and Bob", "Alice, Bob, and Chaz".
fn names_list(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [a, b] => format!("{a} and {b}"),
        many => format!(
            "{}, and {}",
            many[..many.len() - 1].join(", "),
            many[many.len() - 1]
        ),
    }
}

/// One row for the day's dead: lead from the victims, with the wounds and
/// hardship lines that accompanied them riding along as detail.
fn deaths_item(
    msgs: &[shared::messages::GameMessage],
    members: &[usize],
    avatar_of: &impl Fn(&shared::messages::CharacterRef) -> String,
) -> DigestItem {
    use shared::messages::MessagePayload;

    let mut names: Vec<String> = Vec::new();
    let mut avatars: Vec<String> = Vec::new();
    let mut lines: Vec<String> = Vec::new();
    let mut cause: Option<shared::afflictions::DeathCause> = None;
    let mut record = |name: String, avatar: String, line: Option<String>| {
        if !names.contains(&name) {
            names.push(name);
        }
        if !avatars.contains(&avatar) {
            avatars.push(avatar);
        }
        if let Some(line) = line {
            lines.push(line);
        }
    };
    for &j in members {
        let m = &msgs[j];
        let text = |fallback: String| {
            if m.content.trim().is_empty() {
                fallback
            } else {
                humanize(&m.content)
            }
        };
        match &m.payload {
            MessagePayload::CharacterKilled {
                victim,
                cause: death,
                ..
            } => {
                if cause.is_none() {
                    cause = Some(death.clone());
                }
                // The lead line narrates the death; the raw line earns a
                // place only when it adds something (who did it, what
                // hazard). Engine status copy is redundant — or nonsense
                // on rows written before "dies from healthy" was fixed.
                let raw = humanize(&m.content);
                let redundant = raw.ends_with("is dead!")
                    || raw.ends_with("breathes their last.")
                    || raw.ends_with("dies from healthy");
                let line = if raw.is_empty() {
                    Some(format!("{} dies!", victim.name))
                } else if redundant {
                    None
                } else {
                    Some(raw)
                };
                record(victim.name.clone(), avatar_of(victim), line);
            }
            MessagePayload::CharacterWounded { victim, .. } => {
                let line = text(String::new());
                record(
                    victim.name.clone(),
                    avatar_of(victim),
                    (!line.is_empty()).then_some(line),
                );
            }
            MessagePayload::CharacterStarved { character, .. }
            | MessagePayload::CharacterDehydrated { character, .. } => {
                let line = text(String::new());
                record(
                    character.name.clone(),
                    avatar_of(character),
                    (!line.is_empty()).then_some(line),
                );
            }
            _ => {}
        }
    }
    DigestItem::Deaths {
        names,
        avatars,
        lines,
        cause_phrase: cause.as_ref().and_then(cause_death_phrase),
    }
}

fn line_or(content: &str, fallback: impl FnOnce() -> String) -> String {
    let text = content.trim();
    if text.is_empty() {
        fallback()
    } else {
        text.to_string()
    }
}

/// Affliction ids as the engine writes them (snake ids) -> the noun the
/// summary says out loud ("dehydrated" -> "dehydration").
fn affliction_noun(id: &str) -> String {
    match id {
        "wounded" => "wound".to_string(),
        "infected" => "infection".to_string(),
        "missing_arm" => "missing arm".to_string(),
        "missing_leg" => "missing leg".to_string(),
        "broken_bone" => "broken bone".to_string(),
        "starving" => "starvation".to_string(),
        "dehydrated" => "dehydration".to_string(),
        "overheated" => "overheating".to_string(),
        "poisoned" => "poisoning".to_string(),
        "electrocuted" => "electrocution".to_string(),
        "trapped" => "entrapment".to_string(),
        other => other.replace('_', " "),
    }
}

/// Health line for the summary, reworded from the engine's raw message:
/// "dehydrated worsened: moderate -> severe" reads as "dehydration becomes
/// severe", a cascade into infected as "wound got infected". Returns None
/// for payloads without a rewording (the caller falls back to the
/// humanized raw line); needs the content's name prefix.
fn health_line(payload: &shared::messages::MessagePayload, content: &str) -> Option<String> {
    use shared::messages::MessagePayload;
    let name = content.split_once("'s ").map(|(n, _)| n)?;
    match payload {
        MessagePayload::AfflictionProgressed {
            affliction,
            to_severity,
            ..
        } => Some(format!(
            "{}'s {} becomes {}.",
            name,
            affliction_noun(affliction),
            to_severity
        )),
        MessagePayload::AfflictionCascaded {
            from_affliction,
            to_affliction,
            ..
        } => Some(if to_affliction == "infected" {
            format!(
                "{}'s {} got infected.",
                name,
                affliction_noun(from_affliction)
            )
        } else {
            format!(
                "{}'s {} becomes {}.",
                name,
                affliction_noun(from_affliction),
                affliction_noun(to_affliction)
            )
        }),
        _ => None,
    }
}

/// Strip the engine's debug brackets ("[Moderate severity, rolled 4]")
/// and behind-the-scenes parentheticals ("form an alliance (loyal).")
/// from a line shown in the digest. The feed keeps the raw text — this
/// is display-only; those suffixes become debug logs eventually.
fn humanize(text: &str) -> String {
    let t = text.trim();
    // One trailing "(tag)." or "(tag)" — keep the sentence, drop the tag.
    if let Some(i) = t.rfind(" (").filter(|&i| {
        let tail = &t[i + 1..];
        tail.starts_with('(') && (tail.ends_with(')') || tail.ends_with(")."))
    }) {
        let base = t[..i].trim_end();
        return if t[i..].ends_with('.') {
            format!("{base}.")
        } else {
            base.to_string()
        };
    }
    // Debug brackets ride death lines and the like until they are logs.
    let bracket = if t.ends_with(']') {
        t.rfind(" [")
    } else {
        None
    };
    if let Some(i) = bracket {
        return t[..i].trim_end().to_string();
    }
    t.to_string()
}

/// The lead line's cause phrase when the day's deaths share a cause.
/// Only the fall is narrated this way so far; everything else keeps the
/// generic falls./fall.
fn cause_death_phrase(cause: &shared::afflictions::DeathCause) -> Option<String> {
    match cause {
        shared::afflictions::DeathCause::Hazard(kind) if kind.to_string() == "falling debris" => {
            Some("fell to their deaths from a height".to_string())
        }
        _ => None,
    }
}

/// "A's, B's, and C's" — one name stays "A's".
fn possessives(names: &[String]) -> String {
    let parts: Vec<String> = names.iter().map(|n| format!("{n}'s")).collect();
    match parts.len() {
        0 => String::new(),
        1 => parts[0].clone(),
        2 => format!("{} and {}", parts[0], parts[1]),
        _ => format!(
            "{}, and {}",
            parts[..parts.len() - 1].join(", "),
            parts[parts.len() - 1]
        ),
    }
}

fn plural(noun: &str) -> String {
    if noun.ends_with('s') {
        format!("{noun}es")
    } else {
        format!("{noun}s")
    }
}

/// Health lines for a cluster: the same event happening to several
/// goblins becomes one line ("A's, B's, and C's wounds became
/// infected"). Everything else keeps its own line.
fn health_grouped_lines(members: &[usize], msgs: &[shared::messages::GameMessage]) -> Vec<String> {
    use shared::messages::MessagePayload;

    let mut progressed: Vec<(String, String, Vec<String>)> = Vec::new();
    let mut cascaded: Vec<(String, String, Vec<String>)> = Vec::new();
    let mut lines: Vec<String> = Vec::new();
    for &j in members {
        let m = &msgs[j];
        let name = m.content.split_once("'s ").map(|(n, _)| n.to_string());
        match (&m.payload, name) {
            (
                MessagePayload::AfflictionProgressed {
                    affliction,
                    to_severity,
                    ..
                },
                Some(name),
            ) => {
                if let Some((_, _, names)) = progressed
                    .iter_mut()
                    .find(|(a, s, _)| a == affliction && s == to_severity)
                {
                    names.push(name);
                } else {
                    progressed.push((affliction.clone(), to_severity.clone(), vec![name]));
                }
            }
            (
                MessagePayload::AfflictionCascaded {
                    from_affliction,
                    to_affliction,
                    ..
                },
                Some(name),
            ) => {
                if let Some((_, _, names)) = cascaded
                    .iter_mut()
                    .find(|(f, t, _)| f == from_affliction && t == to_affliction)
                {
                    names.push(name);
                } else {
                    cascaded.push((from_affliction.clone(), to_affliction.clone(), vec![name]));
                }
            }
            (_, maybe_name) => {
                let _ = maybe_name;
                if let Some(line) = health_line(&m.payload, &m.content) {
                    lines.push(line);
                } else {
                    let text = humanize(&m.content);
                    if !text.is_empty() {
                        lines.push(text);
                    }
                }
            }
        }
    }
    for (affliction, severity, names) in progressed {
        lines.push(format!(
            "{} {} becomes {}.",
            possessives(&names),
            affliction_noun(&affliction),
            severity
        ));
    }
    for (from, to, names) in cascaded {
        let from_noun = affliction_noun(&from);
        let head = possessives(&names);
        if to == "infected" {
            lines.push(if names.len() == 1 {
                format!("{head} {from_noun} got infected.")
            } else {
                format!("{head} {} became infected.", plural(&from_noun))
            });
        } else {
            let to_noun = affliction_noun(&to);
            lines.push(if names.len() == 1 {
                format!("{head} {from_noun} becomes {to_noun}.")
            } else {
                format!("{head} {} become {to_noun}.", plural(&from_noun))
            });
        }
    }
    lines
}

/// Social lines with the proposal and its acceptance merged into one
/// outcome ("A proposes an alliance and B accepts."). Everything else
/// keeps its own line.
fn social_paired_lines(members: &[usize], msgs: &[shared::messages::GameMessage]) -> Vec<String> {
    use shared::messages::MessagePayload;
    use std::collections::HashSet;

    // Event + outcome on one line: pair a proposal with a later formation
    // BEFORE emitting anything — the proposal must not get its own line.
    let mut used: HashSet<usize> = HashSet::new();
    let mut paired: Vec<(usize, String)> = Vec::new(); // (formation slot, line)
    for (slot, &j) in members.iter().enumerate() {
        let MessagePayload::AllianceFormed { members: formed } = &msgs[j].payload else {
            continue;
        };
        if formed.len() != 2 {
            continue;
        }
        let ids: std::collections::BTreeSet<_> =
            formed.iter().map(|c| c.identifier.clone()).collect();
        let proposal = members[..slot]
            .iter()
            .find(|k| {
                !used.contains(k)
                    && matches!(&msgs[**k].payload,
                    MessagePayload::AllianceProposed { proposer, target }
                        if ids.contains(&proposer.identifier)
                            && ids.contains(&target.identifier))
            })
            .copied();
        if let Some(pj) = proposal
            && let MessagePayload::AllianceProposed { proposer, target } = &msgs[pj].payload
        {
            used.insert(pj);
            used.insert(j);
            paired.push((
                slot,
                format!(
                    "{} proposes an alliance and {} accepts.",
                    proposer.name, target.name
                ),
            ));
        }
    }

    members
        .iter()
        .enumerate()
        .filter_map(|(slot, &j)| {
            if let Some((_, line)) = paired.iter().find(|(s, _)| *s == slot) {
                Some(line.clone())
            } else if used.contains(&j) {
                None // proposal consumed by its pair
            } else {
                let text = humanize(&msgs[j].content);
                (!text.is_empty()).then_some(text)
            }
        })
        .collect()
}

/// Movement keeps each goblin's LAST move of the day — the digest shows
/// where they ended up, not every step.
fn final_moves(
    members: &[usize],
    msgs: &[shared::messages::GameMessage],
    movement: bool,
) -> Vec<usize> {
    use shared::messages::MessagePayload;
    if !movement {
        return members.to_vec();
    }
    let mut last: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    for (i, &j) in members.iter().enumerate() {
        if let MessagePayload::CharacterMoved { character, .. } = &msgs[j].payload {
            last.insert(character.identifier.as_str(), i);
        }
    }
    let keep: std::collections::HashSet<usize> = last.values().copied().collect();
    members
        .iter()
        .enumerate()
        .filter(|(i, j)| {
            keep.contains(i) || !matches!(msgs[**j].payload, MessagePayload::CharacterMoved { .. })
        })
        .map(|(_, j)| *j)
        .collect()
}

/// Compress a day's message stream into digest rows (target: <=20 for a
/// 100+ message day). Combat runs become fight rows — the deaths and loot
/// that directly follow a run attach to it as its outcome — everything
/// else clusters into one row per kind (loot, alliances, movement, misc)
/// or stands alone (deaths with no hazard row to ride, area events —
/// which merge per hazard kind and carry that hazard's deaths). Pure
/// data; templates escape.
/// Messages that read as a fight's outcome rather than as a boundary
/// between fights: deaths, wounds, flee narration (the engine's flee line
/// falls back to `SanityBreak`), and loot changing hands.
fn is_fight_outcome(msg: &shared::messages::GameMessage) -> bool {
    use shared::messages::MessagePayload;
    matches!(
        msg.payload,
        MessagePayload::CharacterKilled { .. }
            | MessagePayload::CharacterWounded { .. }
            | MessagePayload::SanityBreak { .. }
            | MessagePayload::ItemFound { .. }
            | MessagePayload::ItemUsed { .. }
            | MessagePayload::ItemDropped { .. }
            | MessagePayload::PatronGift { .. }
    )
}

/// Noun and location for an area event straight from its structured
/// fields — no prose parsing. Legacy rows (written before `event_name` /
/// `triangle` existed) degrade to the kind's word and the bare area name.
fn area_row_parts(
    area: &shared::messages::AreaRef,
    kind: shared::messages::AreaEventKind,
    event_name: &str,
    triangle: Option<u8>,
) -> (String, String) {
    let noun = if event_name.is_empty() {
        kind_word(kind).to_string()
    } else {
        let mut c = event_name.chars();
        match c.next() {
            Some(f) => format!("{}{}", f.to_uppercase(), c.as_str()),
            None => event_name.to_string(),
        }
    };
    let loc = match triangle {
        Some(n) => format!("{} Triangle {}", area.name, n),
        None => area.name.clone(),
    };
    (noun, loc)
}

fn kind_word(kind: shared::messages::AreaEventKind) -> &'static str {
    use shared::messages::AreaEventKind;
    match kind {
        AreaEventKind::Fire => "Fire",
        AreaEventKind::Flood => "Flood",
        AreaEventKind::Earthquake => "Earthquake",
        AreaEventKind::Hazard => "Danger",
        AreaEventKind::Storm => "Storm",
        AreaEventKind::Other => "Area event",
    }
}

/// CSS-safe colour slug for the gantt bars — one class per kind.
fn kind_slug(kind: shared::messages::AreaEventKind) -> &'static str {
    use shared::messages::AreaEventKind;
    match kind {
        AreaEventKind::Fire => "fire",
        AreaEventKind::Flood => "flood",
        AreaEventKind::Earthquake => "quake",
        AreaEventKind::Hazard => "hazard",
        AreaEventKind::Storm => "storm",
        AreaEventKind::Other => "other",
    }
}

/// Combatants named anywhere in a fight run — recognises the several
/// fragments one fight leaves in the stream.
fn fight_participants(g: &FightGroup<'_>) -> std::collections::BTreeSet<String> {
    use shared::messages::MessagePayload;
    let mut parts = std::collections::BTreeSet::new();
    for m in g.beats.iter().chain(g.joins.iter()) {
        match &m.payload {
            MessagePayload::CombatBeat(b) => {
                parts.insert(b.actor.identifier.to_string());
                if let Some(t) = &b.target {
                    parts.insert(t.identifier.to_string());
                }
            }
            MessagePayload::CombatJoined { character, .. } => {
                parts.insert(character.identifier.to_string());
            }
            _ => {}
        }
    }
    parts
}

/// Death causes that belong to a hazard's digest row, keyed like the
/// hazard's lowercase noun.
fn hazard_death_key(cause: &shared::afflictions::DeathCause) -> Option<String> {
    use shared::afflictions::DeathCause;
    match cause {
        DeathCause::Dehydration => Some("drought".into()),
        DeathCause::Drowning => Some("flood".into()),
        DeathCause::Fire => Some("fire".into()),
        _ => None,
    }
}

/// Lowercase hazard noun for a legacy area event with no event_name.
fn coarse_area_noun(kind: shared::messages::AreaEventKind) -> String {
    kind_word(kind).to_lowercase()
}

/// Which narrative section a story line belongs to in the rendered day
/// summary (art/summary-example.html layout).
#[derive(PartialEq, Clone, Copy)]
enum Section {
    Movement,
    Injuries,
    Health,
    Social,
    Elsewhere,
}

/// One member line of a movement/injuries/social/elsewhere cluster.
struct DigestLine {
    section: Section,
    text: String,
    /// Destination for movement lines ("Sector 5, Triangle 2"), so the
    /// rendered summary can group everyone who moved to the same place.
    dest: Option<String>,
    who: Vec<String>,
    avatars: Vec<String>,
}

/// One piece of the day's story, holding EVERYTHING it will say — the
/// JSON rows projection caps it, the rendered summary never elides.
enum DigestItem {
    Area {
        noun: String,
        locations: Vec<String>,
        deaths: Vec<String>,
    },
    Fight {
        people: Vec<String>,
        avatars: Vec<String>,
        beats: Vec<(bool, String)>,
        deaths: Vec<String>,
        notes: Vec<String>,
        loot: Vec<String>,
        verdict: Option<String>,
    },
    Deaths {
        names: Vec<String>,
        avatars: Vec<String>,
        lines: Vec<String>,
        cause_phrase: Option<String>,
    },
    Lines {
        kind: &'static str,
        lead: &'static str,
        total: usize,
        lines: Vec<DigestLine>,
    },
}

fn day_digest_items(
    msgs: &[shared::messages::GameMessage],
    avatars: &std::collections::HashMap<String, String>,
) -> Vec<(usize, DigestItem)> {
    use shared::messages::MessagePayload;
    use std::collections::{HashMap, HashSet};

    let avatar_of = |c: &shared::messages::CharacterRef| {
        avatars
            .get(c.identifier.as_str())
            .cloned()
            .unwrap_or_else(|| crate::storage::goblin_avatar_url(c.identifier.as_str()))
    };

    // Cluster buckets: first index (placement), kind, member indices.
    #[derive(PartialEq, Clone, Copy)]
    enum Bucket {
        Area,
        Movement,
        Injuries,
        Health,
        Social,
        Other,
    }
    let mut clusters: Vec<(usize, Bucket, Vec<usize>)> = Vec::new();
    let mut items: Vec<(usize, DigestItem)> = Vec::new();

    // Hazard deaths ride their hazard's row instead of standing alone —
    // but only when that hazard has an event row today.
    let mut hazard_nouns: HashSet<String> = HashSet::new();
    let mut hazard_deaths: HashMap<String, Vec<usize>> = HashMap::new();
    for (idx, m) in msgs.iter().enumerate() {
        match &m.payload {
            MessagePayload::AreaEvent {
                event_name, kind, ..
            } => {
                hazard_nouns.insert(if event_name.is_empty() {
                    coarse_area_noun(*kind)
                } else {
                    event_name.to_lowercase()
                });
            }
            MessagePayload::CharacterKilled { cause, .. } => {
                if let Some(key) = hazard_death_key(cause) {
                    hazard_deaths.entry(key).or_default().push(idx);
                }
            }
            _ => {}
        }
    }

    let merged = merge_fight_groups(msgs);
    // Indices whose own row rides a fight row instead: combat payloads
    // and outcome messages inside a merged fight's span.
    let mut attached: HashSet<usize> = HashSet::new();
    for (g, _, _) in &merged {
        let mut w = g.end;
        while w < msgs.len() && is_fight_outcome(&msgs[w]) {
            w += 1;
        }
        for (offset, m) in msgs[g.start..w].iter().enumerate() {
            let j = g.start + offset;
            let combat = matches!(
                m.payload,
                MessagePayload::Combat(_)
                    | MessagePayload::CombatRoundStart { .. }
                    | MessagePayload::CombatBeat(_)
                    | MessagePayload::CombatJoined { .. }
                    | MessagePayload::CombatEnded { .. }
            );
            if combat || is_fight_outcome(m) {
                attached.insert(j);
            }
        }
    }

    // One row for the day's dead: standalone deaths plus the wounds and
    // hardship lines of characters who died. Deaths riding a fight or a
    // hazard row stay there.
    let mut killed_names: HashSet<&str> = HashSet::new();
    for m in msgs {
        if let MessagePayload::CharacterKilled { victim, .. } = &m.payload {
            killed_names.insert(victim.identifier.as_str());
        }
    }
    let mut death_members: Vec<usize> = Vec::new();
    for (idx, m) in msgs.iter().enumerate() {
        if attached.contains(&idx) {
            continue;
        }
        let belongs = match &m.payload {
            MessagePayload::CharacterKilled { cause, .. } => !hazard_death_key(cause)
                .as_ref()
                .is_some_and(|k| hazard_nouns.contains(k)),
            MessagePayload::CharacterWounded { victim, .. } => {
                killed_names.contains(victim.identifier.as_str())
            }
            MessagePayload::CharacterStarved { character, .. }
            | MessagePayload::CharacterDehydrated { character, .. } => {
                killed_names.contains(character.identifier.as_str())
            }
            _ => false,
        };
        if belongs {
            death_members.push(idx);
        }
    }
    let death_set: HashSet<usize> = death_members.iter().copied().collect();

    let mut deaths_emitted = false;
    let mut gi = 0usize;
    let mut i = 0usize;
    while i < msgs.len() {
        // Fight rows come first: their start index is itself `attached`.
        if gi < merged.len() && merged[gi].0.start == i {
            let (g, gap, _) = &merged[gi];
            // Trailing deaths/wounds/loot read as that fight's outcome —
            // consume them into the row while they directly follow it.
            // (Span membership was marked `attached` above.)
            let mut w = g.end;
            while w < msgs.len() && is_fight_outcome(&msgs[w]) {
                w += 1;
            }
            let mut tail: Vec<&shared::messages::GameMessage> = gap
                .iter()
                .copied()
                .filter(|&j| is_fight_outcome(&msgs[j]))
                .map(|j| &msgs[j])
                .collect();
            tail.extend(&msgs[g.end..w]);
            items.push((i, fight_item(g, &tail, &avatar_of)));
            gi += 1;
            i += 1;
            continue;
        }
        if attached.contains(&i) {
            i += 1;
            continue;
        }
        if death_set.contains(&i) {
            if !deaths_emitted {
                deaths_emitted = true;
                items.push((i, deaths_item(msgs, &death_members, &avatar_of)));
            }
            i += 1;
            continue;
        }

        let msg = &msgs[i];
        let bucket = match &msg.payload {
            // Server-log-only pass-through and the stats card: not story.
            MessagePayload::CombatRoundStart { .. }
            | MessagePayload::DaySummary { .. }
            | MessagePayload::CycleStart { .. }
            | MessagePayload::CycleEnd { .. }
            | MessagePayload::PhaseStarted { .. }
            | MessagePayload::PhaseEnded { .. } => None,
            // Standalone deaths and their circumstance lines were collected
            // into the day's death row above; hazard deaths ride theirs.
            MessagePayload::CharacterKilled { .. } => None,
            MessagePayload::AreaEvent { .. } => Some(Bucket::Area),
            MessagePayload::CharacterMoved { .. }
            | MessagePayload::CharacterHidden { .. }
            | MessagePayload::AreaClosed { .. } => Some(Bucket::Movement),
            // Survivors' wounds and hardship read as the day's injuries.
            MessagePayload::CharacterWounded { .. }
            | MessagePayload::CharacterStarved { .. }
            | MessagePayload::CharacterDehydrated { .. } => Some(Bucket::Injuries),
            // Alliances made, proposed, broken — the day's social story.
            MessagePayload::AllianceFormed { .. }
            | MessagePayload::AllianceProposed { .. }
            | MessagePayload::AllianceDissolved { .. }
            | MessagePayload::BetrayalTriggered { .. }
            | MessagePayload::TrustShockBreak { .. } => Some(Bucket::Social),
            // The day's health story: wounds turning, afflictions deepening.
            MessagePayload::AfflictionProgressed { .. }
            | MessagePayload::AfflictionCascaded { .. }
            | MessagePayload::AfflictionAcquired { .. }
            | MessagePayload::WoundInfected { .. }
            | MessagePayload::WoundHealed { .. } => Some(Bucket::Health),
            // Everything else — loot, the rest.
            _ => Some(Bucket::Other),
        };
        if let Some(bucket) = bucket {
            match clusters.iter_mut().find(|(_, b, _)| *b == bucket) {
                Some((_, _, members)) => members.push(i),
                None => clusters.push((i, bucket, vec![i])),
            }
        }
        i += 1;
    }

    for (first, bucket, members) in clusters {
        if bucket == Bucket::Area {
            // One row per hazard kind with its locations merged:
            // "Flood in Hub Triangle 1 and Sector 4 Triangle 3."
            let mut kinds: Vec<(String, Vec<String>)> = Vec::new();
            for &j in &members {
                let shared::messages::MessagePayload::AreaEvent {
                    area,
                    kind,
                    event_name,
                    triangle,
                    ..
                } = &msgs[j].payload
                else {
                    continue;
                };
                let (noun, loc) = area_row_parts(area, *kind, event_name, *triangle);
                let pos = kinds
                    .iter()
                    .position(|(n, _)| n.eq_ignore_ascii_case(&noun));
                let entry = match pos {
                    Some(p) => &mut kinds[p].1,
                    None => {
                        kinds.push((noun, Vec::new()));
                        &mut kinds.last_mut().expect("just pushed").1
                    }
                };
                if !entry.contains(&loc) {
                    entry.push(loc);
                }
            }
            for (noun, locs) in kinds {
                if locs.is_empty() {
                    continue;
                }
                // Deaths from this hazard ride the row; ones already
                // attached to a fight row stay there.
                let deaths: Vec<String> = hazard_deaths
                    .get(&noun.to_lowercase())
                    .map(|idxs| {
                        idxs.iter()
                            .filter(|&&j| !attached.contains(&j))
                            .map(|&j| {
                                let m = &msgs[j];
                                if m.content.trim().is_empty() {
                                    match &m.payload {
                                        shared::messages::MessagePayload::CharacterKilled {
                                            victim,
                                            ..
                                        } => format!("{} dies!", victim.name),
                                        _ => String::new(),
                                    }
                                } else {
                                    humanize(&m.content)
                                }
                            })
                            .filter(|l| !l.is_empty())
                            .collect()
                    })
                    .unwrap_or_default();
                items.push((
                    first,
                    DigestItem::Area {
                        noun,
                        locations: locs,
                        deaths,
                    },
                ));
            }
            continue;
        }
        let (kind, lead) = match bucket {
            // Handled above: one item per hazard kind; deaths emit during the walk.
            Bucket::Area => continue,
            Bucket::Movement => ("movement", "The goblins reposition."),
            _ => ("other", "Elsewhere in the logs."),
        };
        let lines: Vec<DigestLine> = if matches!(bucket, Bucket::Health) {
            health_grouped_lines(&members, msgs)
                .into_iter()
                .map(|text| DigestLine {
                    section: Section::Health,
                    text,
                    dest: None,
                    who: Vec::new(),
                    avatars: Vec::new(),
                })
                .collect()
        } else if matches!(bucket, Bucket::Social) {
            social_paired_lines(&members, msgs)
                .into_iter()
                .map(|text| DigestLine {
                    section: Section::Social,
                    text,
                    dest: None,
                    who: Vec::new(),
                    avatars: Vec::new(),
                })
                .collect()
        } else {
            final_moves(&members, msgs, matches!(bucket, Bucket::Movement))
                .iter()
                .filter_map(|&j| {
                    let m = &msgs[j];
                    let text = m.content.trim();
                    if text.is_empty() {
                        return None;
                    }
                    let (dest, who, avatars) = match &m.payload {
                        MessagePayload::CharacterMoved {
                            character,
                            to,
                            to_sub,
                            ..
                        } => (
                            Some(area_dest(to, *to_sub)),
                            vec![character.name.clone()],
                            vec![avatar_of(character)],
                        ),
                        _ => (None, Vec::new(), Vec::new()),
                    };
                    Some(DigestLine {
                        section: match bucket {
                            Bucket::Movement => Section::Movement,
                            Bucket::Injuries => Section::Injuries,
                            Bucket::Health => Section::Health,
                            Bucket::Social => Section::Social,
                            _ => Section::Elsewhere,
                        },
                        text: health_line(&m.payload, text).unwrap_or_else(|| humanize(text)),
                        dest,
                        who,
                        avatars,
                    })
                })
                .collect()
        };
        items.push((
            first,
            DigestItem::Lines {
                kind,
                lead,
                total: lines.len(),
                lines,
            },
        ));
    }

    items.sort_by_key(|(at, _)| *at);
    items
}

fn area_dest(to: &shared::messages::AreaRef, sub: Option<u8>) -> String {
    match sub {
        Some(n) => format!("{} Triangle {}", to.name, n),
        None => to.name.clone(),
    }
}

/// JSON projection of the digest — the story rows, capped at
/// `DIGEST_MAX_ROWS` with a tail note for what the cap dropped.
pub fn day_digest_rows(
    msgs: &[shared::messages::GameMessage],
    avatars: &std::collections::HashMap<String, String>,
) -> Vec<serde_json::Value> {
    let mut rows: Vec<(usize, serde_json::Value)> = day_digest_items(msgs, avatars)
        .into_iter()
        .map(|(i, item)| (i, item.into_json()))
        .collect();
    if rows.len() > DIGEST_MAX_ROWS {
        let dropped = rows.len() - (DIGEST_MAX_ROWS - 1);
        rows.truncate(DIGEST_MAX_ROWS - 1);
        rows.push((
            usize::MAX,
            digest_row(
                "more",
                vec![],
                format!("…and {dropped} more events."),
                vec![],
                0,
            ),
        ));
    }
    rows.into_iter().map(|(_, row)| row).collect()
}

impl DigestItem {
    /// The capped story-row projection (what the timeline rendered as
    /// JSON rows before the rendered summary).
    fn into_json(self) -> serde_json::Value {
        match self {
            DigestItem::Area {
                noun,
                locations,
                deaths,
            } => {
                let more_locs = locations.len().saturating_sub(3);
                let shown: Vec<&str> = locations.iter().take(3).map(String::as_str).collect();
                let loc_txt = match shown.len() {
                    1 => shown[0].to_string(),
                    2 => format!("{} and {}", shown[0], shown[1]),
                    _ => format!("{}, {}, and {}", shown[0], shown[1], shown[2]),
                };
                let mut lines = deaths;
                let more_lines = lines.len().saturating_sub(DIGEST_CLUSTER_LINES);
                lines.truncate(DIGEST_CLUSTER_LINES);
                digest_row(
                    "area",
                    vec![],
                    format!("{noun} in {loc_txt}."),
                    lines,
                    more_locs + more_lines,
                )
            }
            DigestItem::Fight {
                people,
                avatars,
                beats,
                deaths,
                notes,
                loot,
                verdict,
            } => {
                let sig: Vec<&str> = beats
                    .iter()
                    .filter(|(s, _)| *s)
                    .map(|(_, t)| t.as_str())
                    .collect();
                let ord: Vec<&str> = beats.iter().map(|(_, t)| t.as_str()).collect();
                let (src, _) = if sig.is_empty() { (ord, ()) } else { (sig, ()) };
                let more = if src.is_empty() {
                    0
                } else {
                    src.len().saturating_sub(DIGEST_FIGHT_BEATS)
                };
                let mut lines: Vec<String> = src
                    .iter()
                    .take(DIGEST_FIGHT_BEATS)
                    .map(|s| (*s).to_string())
                    .collect();
                lines.extend(deaths);
                lines.extend(notes);
                lines.extend(loot);
                if let Some(v) = verdict {
                    lines.push(v);
                }
                let listed = names_list(&people);
                let lead = if listed.is_empty() {
                    "A fight breaks out.".to_string()
                } else if people.len() <= 1 {
                    format!("{listed} clashes in combat.")
                } else {
                    format!("{listed} clash in combat.")
                };
                digest_row("fight", avatars, lead, lines, more)
            }
            DigestItem::Deaths {
                names,
                avatars,
                mut lines,
                cause_phrase,
            } => {
                let lead = if names.is_empty() {
                    if lines.is_empty() {
                        "Elsewhere in the logs.".to_string()
                    } else {
                        lines.remove(0)
                    }
                } else {
                    let list = names_list(&names);
                    let phrase = cause_phrase.unwrap_or_else(|| {
                        if names.len() == 1 {
                            "falls".to_string()
                        } else {
                            "fall".to_string()
                        }
                    });
                    format!("{list} {phrase}.")
                };
                let more = lines.len().saturating_sub(DIGEST_CLUSTER_LINES);
                lines.truncate(DIGEST_CLUSTER_LINES);
                digest_row("death", avatars, lead, lines, more)
            }
            DigestItem::Lines {
                kind,
                lead,
                total,
                lines,
            } => {
                let texts: Vec<String> = lines.into_iter().map(|l| l.text).collect();
                let shown: Vec<String> = texts.iter().take(DIGEST_CLUSTER_LINES).cloned().collect();
                let more = total.saturating_sub(shown.len());
                digest_row(kind, vec![], lead.to_string(), shown, more)
            }
        }
    }
}

/// `<li>` fragments folded so long lists show their first entries and put
/// the rest behind a `+N more` disclosure — nothing is dropped.
fn fold_lis(lis: Vec<String>) -> String {
    if lis.len() <= DIGEST_CLUSTER_LINES {
        return lis.concat();
    }
    let shown: String = lis.iter().take(DIGEST_CLUSTER_LINES).cloned().collect();
    let rest: String = lis.iter().skip(DIGEST_CLUSTER_LINES).cloned().collect();
    format!(
        "{shown}<details class=\"digest-more\"><summary>+{} more</summary><ul>{rest}</ul></details>",
        lis.len() - DIGEST_CLUSTER_LINES
    )
}

fn avatar_imgs(avatars: &[String]) -> String {
    let mut out = String::from("<div class=\"digest-avatars\">");
    for a in avatars {
        out.push_str(&format!(
            "<img class=\"digest-avatar\" src=\"{}\" alt=\"\">",
            html_escape(a)
        ));
    }
    out.push_str("</div>");
    out
}

fn section_lis(items: Vec<DigestItem>) -> Vec<String> {
    items
        .into_iter()
        .flat_map(|item| match item {
            DigestItem::Lines { lines, .. } => lines
                .into_iter()
                .map(|l| format!("<li>{}</li>", html_escape(&l.text)))
                .collect(),
            _ => Vec::new(),
        })
        .collect()
}

/// Rendered day summary in the `art/summary-example.html` layout:
/// narrative sections in fixed order, every list complete — overflow
/// folds behind `+N more` disclosures. Nothing is elided.
pub fn render_day_summary(
    msgs: &[shared::messages::GameMessage],
    avatars: &std::collections::HashMap<String, String>,
) -> String {
    let mut areas: Vec<DigestItem> = Vec::new();
    let mut fights: Vec<DigestItem> = Vec::new();
    let mut deaths: Vec<DigestItem> = Vec::new();
    let mut moves: Vec<DigestItem> = Vec::new();
    let mut injuries: Vec<DigestItem> = Vec::new();
    let mut health: Vec<DigestItem> = Vec::new();
    let mut social: Vec<DigestItem> = Vec::new();
    let mut elsewhere: Vec<DigestItem> = Vec::new();
    for (_, item) in day_digest_items(msgs, avatars) {
        let rank = match &item {
            DigestItem::Area { .. } => 0,
            DigestItem::Fight { .. } => 1,
            DigestItem::Deaths { .. } => 2,
            DigestItem::Lines { lines, .. } => match lines.first().map(|l| l.section) {
                Some(Section::Movement) => 3,
                Some(Section::Injuries) => 4,
                Some(Section::Health) => 5,
                Some(Section::Social) => 6,
                _ => 7,
            },
        };
        match rank {
            0 => areas.push(item),
            1 => fights.push(item),
            2 => deaths.push(item),
            3 => moves.push(item),
            4 => injuries.push(item),
            5 => health.push(item),
            6 => social.push(item),
            _ => elsewhere.push(item),
        }
    }

    let mut out = String::new();

    // Events: every hazard, every location, every death that rode it.
    if !areas.is_empty() {
        out.push_str("<section class=\"digest-events\"><header><h3>Events</h3></header><dl>");
        for item in areas {
            if let DigestItem::Area {
                noun,
                locations,
                deaths,
            } = item
            {
                out.push_str("<dt>");
                out.push_str(&html_escape(&noun));
                out.push_str("</dt><dd>");
                out.push_str(&html_escape(&locations.join("; ")));
                out.push_str("</dd>");
                for d in deaths {
                    out.push_str("<dd class=\"event-death\">");
                    out.push_str(&html_escape(&d));
                    out.push_str("</dd>");
                }
            }
        }
        out.push_str("</dl></section>");
    }

    // Combat: one <dl> pair per fight — participants, then the whole
    // fight behind a disclosure whose summary carries the verdict.
    if !fights.is_empty() {
        out.push_str("<section class=\"digest-combat\"><header><h3>Combat</h3></header><dl>");
        for item in fights {
            if let DigestItem::Fight {
                people,
                avatars,
                beats,
                deaths,
                notes,
                loot,
                verdict,
            } = item
            {
                out.push_str("<dt>");
                out.push_str(&avatar_imgs(&avatars));
                out.push_str("<mark>");
                out.push_str(&html_escape(&names_list(&people)));
                out.push_str("</mark></dt><dd><details class=\"combat-details\"><summary>");
                out.push_str(&html_escape(
                    &verdict.unwrap_or_else(|| "Fight record".to_string()),
                ));
                out.push_str("</summary><ol>");
                for (_, beat) in &beats {
                    out.push_str("<li>");
                    out.push_str(&html_escape(beat));
                    out.push_str("</li>");
                }
                for line in deaths.iter().chain(notes.iter()).chain(loot.iter()) {
                    out.push_str("<li>");
                    out.push_str(&html_escape(line));
                    out.push_str("</li>");
                }
                out.push_str("</ol></details></dd>");
            }
        }
        out.push_str("</dl></section>");
    }

    // Deaths: who fell, then everything that surrounded it.
    if !deaths.is_empty() {
        out.push_str("<section class=\"digest-deaths\"><header><h3>Deaths</h3></header>");
        for item in deaths {
            if let DigestItem::Deaths {
                names,
                avatars,
                lines,
                cause_phrase,
            } = item
            {
                let mut lis: Vec<String> = Vec::new();
                if !names.is_empty() {
                    let phrase = cause_phrase.unwrap_or_else(|| {
                        if names.len() == 1 {
                            "falls".to_string()
                        } else {
                            "fall".to_string()
                        }
                    });
                    lis.push(format!(
                        "<li>{}<mark>{}</mark> {}.</li>",
                        avatar_imgs(&avatars),
                        html_escape(&names_list(&names)),
                        phrase
                    ));
                }
                for line in lines {
                    lis.push(format!("<li>{}</li>", html_escape(&line)));
                }
                out.push_str("<ul>");
                out.push_str(&fold_lis(lis));
                out.push_str("</ul>");
            }
        }
        out.push_str("</section>");
    }

    // Movement: everyone who moved to a place reads as one line.
    let mut groups: Vec<(String, Vec<String>, Vec<String>)> = Vec::new();
    let mut plain_moves: Vec<String> = Vec::new();
    for item in moves {
        if let DigestItem::Lines { lines, .. } = item {
            for l in lines {
                match l.dest {
                    Some(dest) => match groups.iter_mut().find(|(d, _, _)| *d == dest) {
                        Some((_, names, imgs)) => {
                            for n in l.who {
                                if !names.contains(&n) {
                                    names.push(n);
                                }
                            }
                            for a in l.avatars {
                                if !imgs.contains(&a) {
                                    imgs.push(a);
                                }
                            }
                        }
                        None => groups.push((dest, l.who, l.avatars)),
                    },
                    None => plain_moves.push(l.text),
                }
            }
        }
    }
    if !groups.is_empty() || !plain_moves.is_empty() {
        let mut lis: Vec<String> = groups
            .into_iter()
            .map(|(dest, names, avatars)| {
                format!(
                    "<li>{}<mark>{}</mark>{} to {}.</li>",
                    avatar_imgs(&avatars),
                    html_escape(&names_list(&names)),
                    if names.len() == 1 { " moves" } else { " move" },
                    html_escape(&dest)
                )
            })
            .collect();
        for text in plain_moves {
            lis.push(format!("<li>{}</li>", html_escape(&text)));
        }
        out.push_str("<section class=\"digest-movement\"><header><h3>Movement</h3></header><ul>");
        out.push_str(&fold_lis(lis));
        out.push_str("</ul></section>");
    }

    for (title, class, items) in [
        ("Injuries", "digest-injuries", injuries),
        ("Health", "digest-health", health),
        ("Social", "digest-social", social),
        ("Elsewhere", "digest-else", elsewhere),
    ] {
        let lis = section_lis(items);
        if lis.is_empty() {
            continue;
        }
        out.push_str(&format!(
            "<section class=\"{class}\"><header><h3>{title}</h3></header><ul>"
        ));
        out.push_str(&fold_lis(lis));
        out.push_str("</ul></section>");
    }

    out
}

// ── Forecast (ov4): arena map + hazard spans at the top of the digest ──

/// One hazard's day summary: where it hit, what it was, and the span
/// of phases it was announced across (the engine re-announces every
/// active cell hazard each phase, so the messages carry the duration).
#[derive(Debug, PartialEq)]
struct ForecastRow {
    area_id: String,
    area: String,
    triangle: Option<u8>,
    noun: String,
    /// Coarse kind slug for the bar colour (`fc-fire`, `fc-quake`, ...).
    kind: &'static str,
    first: shared::messages::Phase,
    last: shared::messages::Phase,
}

/// First letter upper: the noun rides lowercase in the engine prose
/// ("heatwave") but the forecast line reads "Heatwave".
fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

/// Group the day's area events by (area, triangle, noun); first and
/// last phase across the repeats is the "from 02 to 06" span. Legacy
/// rows (no event_name) fall back to the kind word; rows without a
/// triangle stay area-wide.
fn forecast_rows(msgs: &[shared::messages::GameMessage]) -> Vec<ForecastRow> {
    let mut rows: Vec<ForecastRow> = Vec::new();
    for m in msgs {
        let (area_id, area, triangle, noun, kind) = match &m.payload {
            shared::messages::MessagePayload::AreaEvent {
                area,
                kind,
                event_name,
                triangle,
                ..
            } => {
                let raw = if event_name.is_empty() {
                    kind_word(*kind)
                } else {
                    event_name.as_str()
                };
                (
                    area.identifier.to_string(),
                    area.name.clone(),
                    *triangle,
                    capitalize(raw),
                    kind_slug(*kind),
                )
            }
            _ => continue,
        };
        match rows
            .iter_mut()
            .find(|r| r.area_id == area_id && r.triangle == triangle && r.noun == noun)
        {
            Some(r) => {
                if m.phase < r.first {
                    r.first = m.phase;
                }
                if m.phase > r.last {
                    r.last = m.phase;
                }
            }
            None => rows.push(ForecastRow {
                area_id,
                area,
                triangle,
                noun,
                kind,
                first: m.phase,
                last: m.phase,
            }),
        }
    }
    rows.sort_by(|a, b| (&a.area, a.triangle, &a.noun).cmp(&(&b.area, b.triangle, &b.noun)));
    rows
}

fn forecast_line(r: &ForecastRow) -> String {
    let loc = match r.triangle {
        Some(t) => format!("{}, Triangle {}", r.area, t),
        None => r.area.clone(),
    };
    if r.first == r.last {
        format!("{loc}: {} from {}", r.noun, r.first)
    } else {
        format!("{loc}: {} from {} to {}", r.noun, r.first, r.last)
    }
}

/// Bars for one track: start-sorted, packed into lanes, drawn
/// bottom-aligned with the front (later) bar shorter so overlapping
/// spans both stay visible.
fn gantt_track(spans: &[(u8, u8, &'static str, String)]) -> String {
    const SLOTS: f64 = 12.0;
    let mut sorted: Vec<&(u8, u8, &'static str, String)> = spans.iter().collect();
    sorted.sort_by_key(|s| (s.0, s.1));
    let mut lane_end: Vec<u8> = Vec::new();
    let mut out = String::new();
    for s in sorted {
        let k = match lane_end.iter().position(|&end| end < s.0) {
            Some(k) => {
                lane_end[k] = s.1;
                k
            }
            None => {
                lane_end.push(s.1);
                lane_end.len() - 1
            }
        };
        let height = (100 - 32 * k as u32).max(36);
        let z = k + 1;
        let left = f64::from(s.0) / SLOTS * 100.0;
        let width = f64::from(s.1 + 1 - s.0) / SLOTS * 100.0;
        out.push_str(&format!(
            "<span class=\"gantt-bar fc-{}\" style=\"left:{left:.2}%;width:{width:.2}%;height:{height}%;z-index:{z}\" title=\"{}\"></span>",
            s.2,
            html_escape(&s.3),
        ));
    }
    out
}

/// Key under the chart: one swatch per event kind the day saw.
fn forecast_key(rows: &[ForecastRow]) -> String {
    const LABELS: [(&str, &str); 6] = [
        ("fire", "Fire"),
        ("flood", "Flood"),
        ("quake", "Earthquake"),
        ("hazard", "Hazard"),
        ("storm", "Storm"),
        ("other", "Other"),
    ];
    let mut out = String::from("<div class=\"gantt-key\">");
    for (slug, label) in LABELS {
        if rows.iter().any(|r| r.kind == slug) {
            out.push_str(&format!("<span><i class=\"fc-{slug}\"></i>{label}</span>"));
        }
    }
    out.push_str("</div>");
    out
}

/// Gantt-style forecast: the day's twelve phases (06..04) along the
/// top, one row per sector, triangles folded under a disclosure, and
/// a coloured bar per hazard span. Sectors always show; quiet ones
/// are subdued. Sector rows merge their triangles' spans per event.
fn forecast_gantt(rows: &[ForecastRow], sectors: &[(String, String)]) -> String {
    let mut out = String::from(
        "<div class=\"gantt-axis\"><div class=\"gantt-label\"></div><div class=\"gantt-track\">",
    );
    for i in 0..12u8 {
        let hour = (6 + i * 2) % 24;
        out.push_str(&format!("<span class=\"gantt-tick\">{hour:02}</span>"));
    }
    out.push_str("</div></div>");
    // Arena order when we have it; otherwise the day's own areas.
    let mut owned: Vec<(String, String)> = Vec::new();
    let list: &[(String, String)] = if sectors.is_empty() {
        for r in rows {
            if !owned.iter().any(|(id, _)| *id == r.area_id) {
                owned.push((r.area_id.clone(), r.area.clone()));
            }
        }
        owned.sort_by(|a, b| a.1.cmp(&b.1));
        &owned
    } else {
        sectors
    };
    for (id, name) in list {
        let area_rows: Vec<&ForecastRow> = rows.iter().filter(|r| &r.area_id == id).collect();
        if area_rows.is_empty() {
            out.push_str(&format!(
                "<div class=\"gantt-row is-quiet\"><div class=\"gantt-label\">{}</div><div class=\"gantt-track\"></div></div>",
                html_escape(name)
            ));
            continue;
        }
        // Sector line: every triangle's events merged per event kind.
        let mut merged: Vec<(
            String,
            &'static str,
            shared::messages::Phase,
            shared::messages::Phase,
        )> = Vec::new();
        for r in &area_rows {
            match merged
                .iter_mut()
                .find(|(noun, kind, _, _)| noun == &r.noun && *kind == r.kind)
            {
                Some(m) => {
                    if r.first < m.2 {
                        m.2 = r.first;
                    }
                    if r.last > m.3 {
                        m.3 = r.last;
                    }
                }
                None => merged.push((r.noun.clone(), r.kind, r.first, r.last)),
            }
        }
        let spans: Vec<(u8, u8, &'static str, String)> = merged
            .iter()
            .map(|(noun, kind, first, last)| {
                let tip = if first == last {
                    format!("{name}: {noun} from {first}")
                } else {
                    format!("{name}: {noun} from {first} to {last}")
                };
                (first.ord(), last.ord(), *kind, tip)
            })
            .collect();
        let tri_rows: Vec<&ForecastRow> = area_rows
            .iter()
            .filter(|r| r.triangle.is_some())
            .copied()
            .collect();
        if tri_rows.is_empty() {
            out.push_str(&format!(
                "<div class=\"gantt-row gantt-row-sector\"><div class=\"gantt-label\">{}</div><div class=\"gantt-track\">{}</div></div>",
                html_escape(name),
                gantt_track(&spans)
            ));
            continue;
        }
        out.push_str(&format!(
            "<details class=\"gantt-sector\"><summary class=\"gantt-row gantt-row-sector\"><div class=\"gantt-label\">{}</div><div class=\"gantt-track\">{}</div></summary><div class=\"gantt-tris\">",
            html_escape(name),
            gantt_track(&spans)
        ));
        let mut i = 0;
        while i < tri_rows.len() {
            let start = i;
            let t = tri_rows[i].triangle.unwrap();
            while i < tri_rows.len() && tri_rows[i].triangle == Some(t) {
                i += 1;
            }
            let group = &tri_rows[start..i];
            let label = format!("{}, Triangle {t}", group[0].area);
            let spans: Vec<(u8, u8, &'static str, String)> = group
                .iter()
                .map(|r| (r.first.ord(), r.last.ord(), r.kind, forecast_line(r)))
                .collect();
            out.push_str(&format!(
                "<div class=\"gantt-row\"><div class=\"gantt-label\">{}</div><div class=\"gantt-track\">{}</div></div>",
                html_escape(&label),
                gantt_track(&spans)
            ));
        }
        out.push_str("</div></details>");
    }
    out
}

/// Forecast (ov4): the day's hazards as a Gantt — sector rows with a
/// disclosure per triangle, a 06->04 axis, coloured bars, a key at the
/// bottom. Empty when the day had no area events.
pub fn render_forecast(
    msgs: &[shared::messages::GameMessage],
    areas: &[areas::AreaDetails],
) -> String {
    let rows = forecast_rows(msgs);
    if rows.is_empty() {
        return String::new();
    }
    let sectors: Vec<(String, String)> = areas
        .iter()
        .filter_map(|a| {
            let id = a.area?;
            let name = if a.name.is_empty() {
                id.to_string()
            } else {
                a.name.clone()
            };
            Some((id.to_string(), name))
        })
        .collect();
    format!(
        "<section class=\"digest-forecast\"><header><h3>Forecast</h3></header><div class=\"gantt-scroll\"><div class=\"gantt\">{}</div></div>{}</section>",
        forecast_gantt(&rows, &sectors),
        forecast_key(&rows)
    )
}

/// One fight row: participant avatars, a lead sentence, quoted beats,
/// then the outcome — deaths and loot that directly follow the run.
fn fight_item(
    g: &FightGroup<'_>,
    tail: &[&shared::messages::GameMessage],
    avatar_of: &impl Fn(&shared::messages::CharacterRef) -> String,
) -> DigestItem {
    use shared::messages::{CharacterRef, MessagePayload};

    let mut people: Vec<CharacterRef> = Vec::new();
    let join = |c: &CharacterRef, people: &mut Vec<CharacterRef>| {
        if !people.iter().any(|p| p.identifier == c.identifier) {
            people.push(c.clone());
        }
    };
    if let Some(MessagePayload::CombatBeat(first)) = g.beats.first().map(|m| &m.payload) {
        join(&first.actor, &mut people);
        if let Some(t) = &first.target {
            join(t, &mut people);
        }
    }
    for m in &g.joins {
        if let MessagePayload::CombatJoined { character, .. } = &m.payload {
            join(character, &mut people);
        }
    }

    // Beats in stream order with their significance flag: the JSON rows
    // projection quotes significant ones (falling back to ordinary swings),
    // the rendered summary lists every beat.
    let mut beats: Vec<(bool, String)> = Vec::new();
    for m in &g.beats {
        if let MessagePayload::CombatBeat(b) = &m.payload {
            let (text, _) = beat_line(b, &m.content);
            if let Some(line) = text.lines().next().filter(|l| !l.is_empty()) {
                beats.push((b.significant, line.to_string()));
            }
        }
    }

    let mut deaths: Vec<String> = Vec::new();
    let mut notes: Vec<String> = Vec::new();
    let mut loot: Vec<String> = Vec::new();
    for m in tail {
        match &m.payload {
            MessagePayload::CharacterKilled { victim, .. } => {
                join(victim, &mut people);
                deaths.push(format!("{} dies!", victim.name));
            }
            MessagePayload::ItemFound {
                character, item, ..
            } => {
                join(character, &mut people);
                loot.push(humanize(&line_or(&m.content, || {
                    format!("{} takes {}.", character.name, item.name)
                })));
            }
            MessagePayload::ItemUsed { character, item } => {
                join(character, &mut people);
                loot.push(humanize(&line_or(&m.content, || {
                    format!("{} uses {}.", character.name, item.name)
                })));
            }
            MessagePayload::ItemDropped {
                character, item, ..
            } => {
                join(character, &mut people);
                loot.push(humanize(&line_or(&m.content, || {
                    format!("{} drops {}.", character.name, item.name)
                })));
            }
            MessagePayload::PatronGift {
                recipient, item, ..
            } => {
                join(recipient, &mut people);
                loot.push(humanize(&line_or(&m.content, || {
                    format!("{} receives {}.", recipient.name, item.name)
                })));
            }
            // The engine's flee narration falls back to SanityBreak; quote
            // it with the fight, skip empty content.
            MessagePayload::SanityBreak { character } if !m.content.trim().is_empty() => {
                join(character, &mut people);
                notes.push(humanize(&m.content));
            }
            _ => {}
        }
    }
    // No deaths to narrate -> the verdict line carries the outcome.
    // A stream with no closing result says nothing rather than claiming
    // a fight that is already over is still in progress.
    let shown: Vec<&str> = if beats.iter().any(|(s, _)| *s) {
        beats
            .iter()
            .filter(|(s, _)| *s)
            .map(|(_, t)| t.as_str())
            .collect()
    } else {
        beats.iter().map(|(_, t)| t.as_str()).collect()
    };
    let verdict = if g.result.is_some() {
        let mut narrated = shown
            .iter()
            .take(DIGEST_FIGHT_BEATS)
            .copied()
            .chain(deaths.iter().map(String::as_str))
            .chain(notes.iter().map(String::as_str))
            .chain(loot.iter().map(String::as_str));
        narrated
            .all(|l| !l.ends_with("dies!"))
            .then(|| fight_result_text(g.result))
    } else {
        None
    };

    DigestItem::Fight {
        people: people.iter().map(|p| p.name.clone()).collect(),
        avatars: people.iter().map(avatar_of).collect(),
        beats,
        deaths,
        notes,
        loot,
        verdict,
    }
}

pub fn render_commentary_card(seg: &announcers::CommentarySegment) -> String {
    let speaker = seg
        .lines
        .first()
        .map(|l| l.speaker.as_str())
        .unwrap_or("COMMENTATOR");

    let mut ctx = tera::Context::new();
    ctx.insert("day", &seg.day);
    ctx.insert("phase", &seg.phase.to_string());
    ctx.insert(
        "lines",
        &seg.lines
            .iter()
            .map(|l| l.text.as_str())
            .collect::<Vec<_>>(),
    );
    ctx.insert("speaker", speaker);
    crate::templates::tera_engine::render("commentary_card.html", &ctx)
}

pub fn render_character_row(
    character: &characters::Character,
    game_id: &str,
    storage: &dyn crate::storage::StorageBackend,
) -> String {
    let is_alive = character.is_alive();
    let health = character.effective_health();
    let health_class = if health > 60 {
        "high"
    } else if health > 20 {
        "mid"
    } else if health > 0 {
        "low"
    } else {
        "empty"
    };
    // Avatar where it belongs (81u): the uploaded image, else the DiceBear
    // fallback seeded by identifier — same rule as the my-goblins page.
    let avatar_src = match character.avatar.as_deref() {
        Some(path) => storage.public_url(path),
        None => crate::storage::goblin_avatar_url(&character.identifier),
    };
    let avatar_color = if is_alive {
        "var(--broad-accent)"
    } else {
        "var(--broad-danger)"
    };
    let status_class = if is_alive { "alive" } else { "dead" };
    let status_text = if is_alive { "ALIVE" } else { "DEAD" };
    let dead_class = if !is_alive { " dead" } else { "" };
    let character_id = &character.identifier;
    let team_color = world::clans::team_color(character.team);

    format!(
        r#"<a href="/games/{game_id}/characters/{character_id}" class="roster-row{dead_class}" style="text-decoration:none;color:inherit;display:block;">
          <div>
            <div class="roster-avatar" style="border-color:{avatar_color};color:{avatar_color}"><img src="{avatar_src}" alt=""></div>
            <div class="roster-info">
              <span class="roster-name">{name}</span>
              <span class="roster-clan" style="background:{team_hex};color:#fff;padding:1px 6px;border-radius:3px;" title="{team_title}">{team_name}</span>
            </div>
            <div class="roster-health">
              <div class="roster-health-bar">
                <div class="roster-health-fill {health_class}" style="width:{health}%;"></div>
              </div>
            </div>
            <span class="roster-status {status_class}">{status_text}</span>
          </div>
        </a>"#,
        name = html_escape(&character.name),
        team_hex = team_color.hex,
        team_name = team_color.name,
        team_title = world::clans::team_label(character.team),
    )
}

pub fn render_character_card(character: &characters::Character) -> String {
    let is_alive = character.is_alive();
    let health = character.effective_health();
    let _health_class = if health > 60 {
        "high"
    } else if health > 20 {
        "mid"
    } else if health > 0 {
        "low"
    } else {
        "empty"
    };
    let status_class = if is_alive { "alive" } else { "dead" };
    let status_text = if is_alive { "ALIVE" } else { "DEAD" };
    let hunger = hunger_label(character.hunger);
    let hunger_c = hunger_color(character.hunger);
    let thirst = thirst_label(character.thirst);
    let thirst_c = thirst_color(character.thirst);
    let stamina = stamina_label(character.stamina, character.max_stamina);
    let stamina_c = stamina_color(character.stamina, character.max_stamina);

    format!(
        r#"<div class="character-card">
          <div class="card-top">
            <span class="card-name">{name}</span>
            <span class="card-status {status_class}">{status_text}</span>
          </div>
          <div class="card-stats">
            <div>HP <span class="stat-val">{health}</span></div>
            <div>STR <span class="stat-val">{strength}</span></div>
            <div>DEF <span class="stat-val">{defense}</span></div>
            <div>INT <span class="stat-val">{intelligence}</span></div>
          </div>
          <div class="card-bands">
            <span style="color:{hunger_c}">{hunger}</span>
            <span style="color:{thirst_c}">{thirst}</span>
            <span style="color:{stamina_c}">{stamina}</span>
          </div>
        </div>"#,
        name = html_escape(&character.name),
        strength = character.attributes.strength,
        defense = character.attributes.toughness,
        intelligence = character.attributes.intelligence,
    )
}

pub fn render_character_detail(character: &characters::Character, _game_id: &str) -> String {
    let is_alive = character.is_alive();
    let health = character.effective_health();
    let status_class = if is_alive { "alive" } else { "dead" };
    let status_text = if is_alive { "ALIVE" } else { "DEAD" };
    let hunger = hunger_label(character.hunger);
    let hunger_c = hunger_color(character.hunger);
    let thirst = thirst_label(character.thirst);
    let thirst_c = thirst_color(character.thirst);
    let stamina = stamina_label(character.stamina, character.max_stamina);
    let stamina_c = stamina_color(character.stamina, character.max_stamina);
    let team_color = world::clans::team_color(character.team);
    let team_label = world::clans::team_label(character.team);
    let clan_name_line = if character.clan_name.is_empty() {
        String::new()
    } else {
        format!(
            "<div style=\"color:var(--muted);\">Clan: {}</div>",
            html_escape(&character.clan_name)
        )
    };

    let mut items_html = String::new();
    for item in &character.items {
        items_html.push_str(&format!(
            "<span class=\"item-tag\">{}</span>",
            html_escape(&item.name)
        ));
    }
    if items_html.is_empty() {
        items_html = "<span style=\"color:var(--muted);font-size:var(--fs-xs);\">No items</span>"
            .to_string();
    }

    let mut afflictions_html = String::new();
    for kind in character.afflictions.keys() {
        afflictions_html.push_str(&format!(
            "<span class=\"affliction-badge severity-moderate\">{}</span>",
            html_escape(&format!("{:?}", kind))
        ));
    }

    // Trait rows render through the Tera partial (pure data in, escaped
    // markup out); only the wrapper div lives in this format! string.
    let traits_block = if character.traits.is_empty() {
        String::new()
    } else {
        format!(
            "<div class=\"card-traits\">{}</div>",
            render_trait_panel(&character.traits, &character.temporary_traits)
        )
    };

    format!(
        r#"<div class="detail-header">
          <div>
            <h1>{name}</h1>
            <span class="card-status {status_class}">{status_text}</span>
            <div><span style="display:inline-block;width:10px;height:10px;border-radius:2px;background:{team_hex};vertical-align:middle;margin-right:4px;"></span>{team_label}</div>
            {clan_name_line}
          </div>
        </div>
        <div class="card-stats">
          <div>HP <span class="stat-val">{health}</span></div>
          <div>STR <span class="stat-val">{strength}</span></div>
          <div>DEF <span class="stat-val">{defense}</span></div>
          <div>INT <span class="stat-val">{intelligence}</span></div>
        </div>
        <div class="card-bands">
          <span style="color:{hunger_c}">{hunger}</span>
          <span style="color:{thirst_c}">{thirst}</span>
          <span style="color:{stamina_c}">{stamina}</span>
        </div>
        <div class="card-items">{items}</div>
        <div class="card-afflictions">{afflictions}</div>
        {traits_block}"#,
        name = html_escape(&character.name),
        team_hex = team_color.hex,
        team_label = team_label,
        clan_name_line = clan_name_line,
        strength = character.attributes.strength,
        defense = character.attributes.toughness,
        intelligence = character.attributes.intelligence,
        items = items_html,
        afflictions = afflictions_html,
        traits_block = traits_block,
    )
}

/// Trait rows for one character, rendered through the `trait_list.html`
/// partial (spec §10.7: Boon/Curse tag + effect lines, Personality name
/// only). Rust passes pure [`characters::traits::TraitView`] data; Tera
/// owns the markup and escapes it. Temporary traits (event boons/curses
/// with an N-game duration, see `Character::temporary_traits`) get their
/// games-left count attached from `temporary_traits`.
pub fn render_trait_panel(
    traits: &[characters::traits::Trait],
    temporary_traits: &std::collections::BTreeMap<characters::traits::Trait, u32>,
) -> String {
    let views: Vec<characters::traits::TraitView> = traits
        .iter()
        .map(|t| match temporary_traits.get(t) {
            Some(&games_remaining) => t.with_games_remaining(games_remaining),
            None => t.view(),
        })
        .collect();
    let mut ctx = tera::Context::new();
    ctx.insert("traits", &views);
    crate::templates::tera_engine::render("trait_list.html", &ctx)
}

/// Trait presentation data from a persisted character row: the `traits`
/// field is an array of PascalCase variant names, and a row's
/// `temporary_traits` map (Trait -> games remaining) attaches the
/// games-left countdown to the matching views. A missing or unknown
/// array degrades to no traits rather than failing the page.
pub fn trait_views_from_row(row: &serde_json::Value) -> Vec<characters::traits::TraitView> {
    let temporary: std::collections::BTreeMap<characters::traits::Trait, u32> = row
        .get("temporary_traits")
        .cloned()
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default();
    row.get("traits")
        .cloned()
        .and_then(|v| serde_json::from_value::<Vec<characters::traits::Trait>>(v).ok())
        .map(|traits| {
            traits
                .iter()
                .map(|t| match temporary.get(t) {
                    Some(&games_remaining) => t.with_games_remaining(games_remaining),
                    None => t.view(),
                })
                .collect()
        })
        .unwrap_or_default()
}

const ALLIANCE_COLORS: &[&str] = &[
    "var(--broad-accent)",
    "var(--info)",
    "var(--gold)",
    "var(--purple)",
    "var(--waiting)",
    "var(--running)",
    "var(--danger)",
];

pub struct AllianceGroup {
    pub name: String,
    pub color: &'static str,
    pub characters: Vec<usize>,
}

pub fn build_alliance_groups(characters: &[&characters::Character]) -> Vec<AllianceGroup> {
    let n = characters.len();
    let mut parent: Vec<usize> = (0..n).collect();

    fn find(parent: &mut [usize], x: usize) -> usize {
        if parent[x] != x {
            parent[x] = find(parent, parent[x]);
        }
        parent[x]
    }

    fn union(parent: &mut [usize], a: usize, b: usize) {
        let ra = find(parent, a);
        let rb = find(parent, b);
        if ra != rb {
            parent[ra] = rb;
        }
    }

    let id_to_idx: std::collections::HashMap<String, usize> = characters
        .iter()
        .enumerate()
        .map(|(i, t)| (t.id.to_string(), i))
        .collect();

    for (i, character) in characters.iter().enumerate() {
        for ally_id in &character.allies {
            if let Some(&j) = id_to_idx.get(&ally_id.to_string()) {
                union(&mut parent, i, j);
            }
        }
    }

    let mut groups: std::collections::HashMap<usize, Vec<usize>> = std::collections::HashMap::new();
    for i in 0..n {
        let root = find(&mut parent, i);
        groups.entry(root).or_default().push(i);
    }

    let mut alliance_groups: Vec<AllianceGroup> = groups
        .into_iter()
        .enumerate()
        .map(|(color_idx, (_, indices))| {
            let color = ALLIANCE_COLORS[color_idx % ALLIANCE_COLORS.len()];
            let name = if indices.len() == 1 {
                "SOLO".to_string()
            } else {
                format!("ALLIANCE {}", color_idx + 1)
            };
            AllianceGroup {
                name,
                color,
                characters: indices,
            }
        })
        .collect();

    alliance_groups.sort_by(|a, b| {
        let a_alive = a
            .characters
            .iter()
            .filter(|&&i| characters[i].is_alive())
            .count();
        let b_alive = b
            .characters
            .iter()
            .filter(|&&i| characters[i].is_alive())
            .count();
        b_alive.cmp(&a_alive)
    });

    alliance_groups
}

pub fn render_alliance_group(
    group: &AllianceGroup,
    characters: &[&characters::Character],
    game_id: &str,
    storage: &dyn crate::storage::StorageBackend,
) -> String {
    let alive_count = group
        .characters
        .iter()
        .filter(|&&i| characters[i].is_alive())
        .count();

    let mut rows = String::new();
    for &idx in &group.characters {
        rows.push_str(&render_character_row(characters[idx], game_id, storage));
    }

    format!(
        r#"<div class="alliance-group">
          <div class="alliance-header" style="border-left-color:{color};">
            <span class="alliance-name">{name}</span>
            <span class="alliance-count">{alive_count}/{total} alive</span>
          </div>
          {rows}
        </div>"#,
        color = group.color,
        name = group.name,
        total = group.characters.len(),
    )
}

pub struct TeamGroup<'a> {
    pub team: u32,
    pub alive_count: usize,
    pub total: usize,
    pub characters: Vec<&'a characters::Character>,
}

pub fn build_team_groups<'a>(characters: &[&'a characters::Character]) -> Vec<TeamGroup<'a>> {
    let mut groups: std::collections::HashMap<u32, Vec<&characters::Character>> =
        std::collections::HashMap::new();
    for &character in characters {
        groups.entry(character.team).or_default().push(character);
    }
    let mut result: Vec<TeamGroup<'a>> = groups
        .into_iter()
        .map(|(team, members)| {
            let alive_count = members.iter().filter(|t| t.is_alive()).count();
            TeamGroup {
                team,
                alive_count,
                total: members.len(),
                characters: members,
            }
        })
        .collect();
    result.sort_by_key(|g| g.team);
    result
}

pub fn render_team_group(
    group: &TeamGroup,
    game_id: &str,
    storage: &dyn crate::storage::StorageBackend,
) -> String {
    let mut rows = String::new();
    for character in &group.characters {
        rows.push_str(&render_character_row(character, game_id, storage));
    }
    let team_color = world::clans::team_color(group.team);
    format!(
        r#"<div class="clan-group">
          <div class="alliance-header" style="border-left-color:var(--broad-accent);">
            <span class="alliance-name"><span style="display:inline-block;width:10px;height:10px;border-radius:2px;background:{hex};vertical-align:middle;margin-right:4px;"></span>{label}</span>
            <span class="alliance-count">{alive}/{total} alive</span>
          </div>
          {rows}
        </div>"#,
        hex = team_color.hex,
        label = world::clans::team_label(group.team),
        alive = group.alive_count,
        total = group.total,
    )
}

// iak: the map renders client-side now — this payload is the contract
// between the play page and arena-map.js. Geometry (to_pixel, wedge
// centroids) lives in the renderer; the server only ships data.

#[derive(Debug, serde::Serialize, PartialEq)]
pub struct MapState {
    pub areas: Vec<MapArea>,
    pub tokens: Vec<MapToken>,
}

#[derive(Debug, serde::Serialize, PartialEq)]
pub struct MapArea {
    pub id: areas::AreaId,
    pub name: String,
    pub q: i32,
    pub r: i32,
    /// Area-wide base terrain; fallback fill when sub_tiles is empty.
    pub terrain: String,
    pub open: bool,
    pub sub_tiles: Vec<MapSubTile>,
    pub hazards: Vec<MapHazard>,
    pub items: usize,
}

#[derive(Debug, serde::Serialize, PartialEq)]
pub struct MapSubTile {
    /// BaseTerrain variant name ("Forest", ...) — keys the renderer palette.
    pub terrain: String,
    pub feature: Option<String>,
}

#[derive(Debug, serde::Serialize, PartialEq)]
pub struct MapHazard {
    pub event: String,
    pub sub: u8,
    pub blocks_left: u8,
}

#[derive(Debug, serde::Serialize, PartialEq)]
pub struct MapToken {
    pub id: String,
    pub name: String,
    pub team_hex: &'static str,
    pub area: areas::AreaId,
    pub sub: u8,
    pub alive: bool,
    /// Avatar URL: the uploaded image, else the DiceBear fallback seeded by
    /// identifier — same rule as the roster (81u).
    pub avatar: String,
}

pub fn build_map_state(
    areas: &[areas::AreaDetails],
    characters: &[&characters::Character],
    storage: &dyn crate::storage::StorageBackend,
) -> MapState {
    let mut out: Vec<MapArea> = areas
        .iter()
        .filter_map(|a| {
            let id = a.area?;
            let ax = a.axial.unwrap_or_else(|| areas::location::area_axial(id));
            Some(MapArea {
                id,
                name: if a.name.is_empty() {
                    id.to_string()
                } else {
                    a.name.clone()
                },
                q: ax.q,
                r: ax.r,
                terrain: format!("{:?}", a.terrain.base),
                open: a.is_open(),
                sub_tiles: a
                    .sub_tiles
                    .iter()
                    .map(|t| MapSubTile {
                        terrain: format!("{:?}", t.terrain),
                        feature: t.feature.clone(),
                    })
                    .collect(),
                hazards: a
                    .cell_hazards
                    .iter()
                    .map(|h| MapHazard {
                        event: h.event.to_string(),
                        sub: h.sub.index(),
                        blocks_left: h.blocks_left,
                    })
                    .collect(),
                items: a.items.len(),
            })
        })
        .collect();
    // Stable order for tests; the renderer positions by q/r anyway.
    out.sort_by_key(|a| (a.q, a.r));

    let mut tokens: Vec<MapToken> = characters
        .iter()
        .map(|c| MapToken {
            id: c.identifier.clone(),
            name: c.name.clone(),
            team_hex: world::clans::team_color(c.team).hex,
            area: c.location.area,
            sub: c.location.sub.index(),
            alive: c.is_alive(),
            avatar: match c.avatar.as_deref() {
                Some(path) => storage.public_url(path),
                None => crate::storage::goblin_avatar_url(&c.identifier),
            },
        })
        .collect();
    tokens.sort_by(|a, b| a.id.cmp(&b.id));

    MapState { areas: out, tokens }
}

/// JSON for the `<script type="application/json">` embed: `<` escaped so
/// a hostile name can't break out of the script element.
pub fn map_state_json(
    areas: &[areas::AreaDetails],
    characters: &[&characters::Character],
    storage: &dyn crate::storage::StorageBackend,
) -> String {
    serde_json::to_string(&build_map_state(areas, characters, storage))
        .expect("MapState is always serializable")
        .replace('<', "\\u003c")
}

#[cfg(test)]
mod map_state_tests {
    use super::*;
    use areas::hex::{Axial, SubTriangle};
    use areas::location::Location;

    fn storage() -> crate::storage::LocalStorage {
        crate::storage::LocalStorage::new("/tmp/gg-map-state-test", "/uploads")
    }

    fn area(id: areas::AreaId) -> areas::AreaDetails {
        areas::AreaDetails {
            area: Some(id),
            name: format!("The {id}"),
            ..Default::default()
        }
    }

    #[test]
    fn positions_come_from_axial_with_default_fallback() {
        let mut with_coords = area(areas::AreaId::sector1());
        with_coords.axial = Some(Axial::new(2, -1));
        let no_coords = area(areas::AreaId::hub());
        let state = build_map_state(&[with_coords, no_coords], &[], &storage());

        assert_eq!(state.areas.len(), 2);
        let s1 = state
            .areas
            .iter()
            .find(|a| a.id == areas::AreaId::sector1())
            .expect("sector1 area present");
        assert_eq!((s1.q, s1.r), (2, -1));
        let hub = state
            .areas
            .iter()
            .find(|a| a.id == areas::AreaId::hub())
            .expect("hub area present");
        // No axial on the row: falls back to the default layout (pre-zkp.2).
        assert_eq!((hub.q, hub.r), (0, 0));
    }

    #[test]
    fn area_without_id_is_skipped() {
        let helper = areas::AreaDetails {
            name: "route helper".into(),
            ..Default::default()
        };
        let state = build_map_state(&[helper], &[], &storage());
        assert!(state.areas.is_empty());
    }

    #[test]
    fn hazards_sub_tiles_and_items_ride_the_payload() {
        let mut a = area(areas::AreaId::hub());
        a.sub_tiles = vec![areas::preset::SubTile {
            terrain: world::terrain::BaseTerrain::Forest,
            feature: Some("Hidden Valley".into()),
            flavor: None,
        }];
        a.cell_hazards = vec![areas::CellHazard {
            sub: SubTriangle::new(2),
            event: areas::events::AreaEvent::Avalanche,
            blocks_left: 3,
        }];
        let state = build_map_state(&[a], &[], &storage());
        let hub = &state.areas[0];
        assert!(!hub.open);
        assert_eq!(hub.terrain, "Clearing"); // AreaDetails::default terrain
        assert_eq!(hub.sub_tiles.len(), 1);
        assert_eq!(hub.sub_tiles[0].terrain, "Forest");
        assert_eq!(hub.sub_tiles[0].feature.as_deref(), Some("Hidden Valley"));
        assert_eq!(hub.hazards.len(), 1);
        assert_eq!(hub.hazards[0].sub, 2);
        assert_eq!(hub.hazards[0].blocks_left, 3);
        assert_eq!(hub.items, 0);
    }

    #[test]
    fn tokens_carry_team_color_position_and_liveness() {
        let mut goblin = characters::Character::new("Stinky".into(), Some(2), None);
        goblin.location = Location::new(areas::AreaId::sector1(), SubTriangle::new(3));
        let refs: Vec<&characters::Character> = vec![&goblin];
        let state = build_map_state(&[], &refs, &storage());

        assert_eq!(state.tokens.len(), 1);
        let t = &state.tokens[0];
        assert_eq!(t.id, goblin.identifier);
        assert_eq!(t.name, "Stinky");
        assert_eq!(t.team_hex, world::clans::team_color(2).hex);
        assert_eq!(t.area, areas::AreaId::sector1());
        assert_eq!(t.sub, 3);
        assert!(t.alive);
    }

    #[test]
    fn tokens_carry_avatar_by_roster_rule() {
        let mut uploaded =
            characters::Character::new("Uppy".into(), Some(1), Some("avatars/uppy.png".into()));
        uploaded.location = Location::new(areas::AreaId::hub(), SubTriangle::new(0));
        let mut plain = characters::Character::new("Plaino".into(), Some(1), None);
        plain.location = Location::new(areas::AreaId::hub(), SubTriangle::new(1));
        let refs: Vec<&characters::Character> = vec![&uploaded, &plain];

        let state = build_map_state(&[], &refs, &storage());

        let uppy = state
            .tokens
            .iter()
            .find(|t| t.name == "Uppy")
            .expect("uploaded token present");
        assert!(
            uppy.avatar.ends_with("/uploads/avatars/uppy.png"),
            "uploaded path resolved through storage: {}",
            uppy.avatar
        );
        let plaino = state
            .tokens
            .iter()
            .find(|t| t.name == "Plaino")
            .expect("fallback token present");
        // Not a storage URL: a DiceBear data URI (idRandomization makes
        // the bytes differ per call, so compare shape, not equality).
        assert!(
            plaino.avatar.starts_with("data:image/svg"),
            "fallback should be a DiceBear data URI: {}",
            &plaino.avatar[..plaino.avatar.len().min(48)]
        );
    }

    #[test]
    fn json_embed_escapes_script_breakout() {
        let mut hostile = area(areas::AreaId::hub());
        hostile.name = "</script><script>alert(1)</script>".into();
        let json = map_state_json(&[hostile], &[], &storage());
        assert!(!json.contains('<'), "raw < leaked: {json}");
        assert!(json.contains("\\u003c/script>"), "missing escape: {json}");
    }
}

#[cfg(test)]
mod day_summary_card_tests {
    use super::*;
    use shared::messages::{
        CharacterRef, DayKillLeader, DayRollup, GameMessage, GoblinDaySummary, MessagePayload,
        MessageSource, Phase,
    };

    fn summary_message() -> GameMessage {
        GameMessage::new(
            MessageSource::Game("g".into()),
            1,
            Phase::DAY_START,
            11,
            0,
            "game:g".into(),
            "Day 1: 1 fallen, 23 standing.".into(),
            MessagePayload::DaySummary {
                day: 1,
                rollup: DayRollup {
                    deaths: 1,
                    kill_leaders: vec![DayKillLeader {
                        character: CharacterRef {
                            identifier: "k".into(),
                            name: "Ash <Bane>".into(),
                        },
                        kills: 2,
                    }],
                    alliances_formed: 1,
                    alliances_dissolved: 0,
                    betrayals: 0,
                    items_found: 3,
                    items_used: 2,
                    survivors: 23,
                    fallen: 1,
                },
                goblins: vec![GoblinDaySummary {
                    character: CharacterRef {
                        identifier: "c".into(),
                        name: "Ash <Bane>".into(),
                    },
                    team: 1,
                    kills: 2,
                    wounds_taken: 1,
                    items_found: 3,
                    items_used: 2,
                    alliance_changes: 1,
                    alive: true,
                    blood: 820,
                    sanity: 100,
                }],
            },
        )
    }

    #[test]
    fn day_summary_card_shows_rollup_and_goblins() {
        let html = render_event_card(&summary_message());
        assert!(html.contains("DAY SUMMARY"), "badge: {html}");
        assert!(html.contains("1 fallen, 23 standing"), "rollup: {html}");
        assert!(
            html.contains("Kills: Ash &lt;Bane&gt; (2)"),
            "leaders: {html}"
        );
        assert!(html.contains("1 goblins"), "goblin count: {html}");
        assert!(html.contains("Ash &lt;Bane&gt;"), "escaped name: {html}");
        assert!(html.contains("820 hp"), "state snapshot: {html}");
        assert!(html.contains("<details"), "collapsible rows: {html}");
        // Plain messages still render through the plain card.
        let plain = GameMessage::new(
            MessageSource::Game("g".into()),
            1,
            Phase::DAY_START,
            1,
            0,
            "game:g".into(),
            "someone fell".into(),
            MessagePayload::CharacterBledOut {
                character: CharacterRef {
                    identifier: "c".into(),
                    name: "C".into(),
                },
            },
        );
        let html = render_event_card(&plain);
        assert!(!html.contains("DAY SUMMARY"), "plain path: {html}");
        assert!(html.contains("event-card"), "{html}");
        // Regression: plain-card timestamps use Phase's Display (the
        // hour), not its Debug ("PHASE(12)").
        assert!(!html.contains("PHASE("), "{html}");
    }

    /// Commentary segments render through commentary_card.html (Tera).
    #[test]
    fn commentary_card_renders_via_partial() {
        let seg = announcers::CommentarySegment {
            id: String::new(),
            game_id: "g".into(),
            day: 1,
            phase: "06".into(),
            lines: vec![announcers::CommentaryLine {
                speaker: "Verity".into(),
                text: "A <coup> at dawn".into(),
            }],
            generated_at: chrono::Utc::now(),
            model_used: "test".into(),
        };
        let html = render_commentary_card(&seg);
        assert!(html.contains("comment-speaker"), "{html}");
        assert!(html.contains("Verity"), "{html}");
        // Tera autoescapes: raw markup in line text must not survive.
        assert!(!html.contains("<coup>"), "{html}");
    }

    /// The timeline template passes pre-rendered cards straight through —
    /// prove a DaySummary card survives the full page render.
    #[test]
    fn timeline_template_renders_day_summary_card() {
        let auth = crate::templates::AuthState::Guest {
            csrf_token: "csrf".into(),
        };
        let mut ctx = crate::templates::tera_engine::base_context("Timeline", &auth);
        let card = render_event_card(&summary_message());
        ctx.insert("game_id", "g");
        ctx.insert("game_name", "Game");
        ctx.insert("current_day", &1u32);
        ctx.insert("current_phase", "06");
        ctx.insert(
            "periods",
            &[shared::messages::PeriodSummary {
                day: 1,
                phase: shared::messages::Phase::DAY_START,
                deaths: 1,
                event_count: 5,
                is_current: true,
            }],
        );
        ctx.insert("filter", "");
        ctx.insert("character_filter", "");
        ctx.insert("characters", &Vec::<shared::messages::CharacterRef>::new());
        ctx.insert("rendered_events", &[card]);
        // Cards render only once a period is selected (grid view otherwise).
        ctx.insert("selected_day", &Some(1u32));
        ctx.insert("selected_phase", &Some("04".to_string()));
        ctx.insert(
            "filter_options",
            &vec![serde_json::json!({"value": "", "label": "All", "icon_name": "list"})],
        );
        ctx.insert(
            "days",
            &[serde_json::json!({"day": 1, "event_count": 5, "is_current": true})],
        );
        ctx.insert("has_events", &true);
        ctx.insert("day_event_count", &5);

        let html = crate::templates::tera_engine::render("timeline.html", &ctx);
        assert!(html.contains("DAY SUMMARY"), "badge missing: {html}");
        assert!(html.contains("1 fallen, 23 standing"), "rollup missing");
        assert!(html.contains("<tbody>"), "goblin rows missing");
        assert!(html.contains("Ash &lt;Bane&gt;"), "goblin row missing");
    }

    // ---- Multi-round combat cards ----

    use shared::combat_beat::{
        BeatOutcome, CombatActionKind, CombatBeat, CombatResult, StressReport, SwingOutcome,
    };
    fn cref(name: &str) -> CharacterRef {
        CharacterRef {
            identifier: format!("id-{name}").into(),
            name: name.to_string(),
        }
    }

    fn beat(
        round: u32,
        actor: &str,
        target: &str,
        outcome: BeatOutcome,
        significant: bool,
    ) -> GameMessage {
        let action = match &outcome {
            BeatOutcome::Swing { .. } => CombatActionKind::Attack,
            BeatOutcome::Fled | BeatOutcome::FailedFlee => CombatActionKind::Flee,
            BeatOutcome::Cowered => CombatActionKind::Cower,
            BeatOutcome::Spared => CombatActionKind::Spare,
            BeatOutcome::Executed { .. } => CombatActionKind::Execute,
            BeatOutcome::ItemUsed => CombatActionKind::UseItem {
                item: shared::messages::ItemRef {
                    identifier: "i1".into(),
                    name: "Potion".into(),
                },
            },
            BeatOutcome::CalledAlly => CombatActionKind::CallAlly,
            // The cheat lands as a lunging attack — the beat's own label
            // ("fingers crossed") carries the story.
            BeatOutcome::FingersCrossed => CombatActionKind::Attack,
        };
        let msg = format!("{actor} beat content");
        GameMessage::new(
            MessageSource::Game("g".into()),
            2,
            Phase::DAY_START,
            5,
            round,
            "game:g".into(),
            msg,
            MessagePayload::CombatBeat(CombatBeat {
                round,
                order: 0,
                actor: cref(actor),
                action,
                target: Some(cref(target)),
                weapon: None,
                shield: None,
                wear: vec![],
                outcome,
                significant,
            }),
        )
    }

    fn swing_miss() -> BeatOutcome {
        BeatOutcome::Swing {
            outcome: SwingOutcome::Miss,
            stress: StressReport::default(),
            actor_stamina_cost: 0,
            target_stamina_cost: 0,
        }
    }

    fn swing_kill() -> BeatOutcome {
        BeatOutcome::Swing {
            outcome: SwingOutcome::Kill { damage: 40 },
            stress: StressReport::default(),
            actor_stamina_cost: 5,
            target_stamina_cost: 2,
        }
    }

    /// vt9 replay: every round open, round anchors present, nav facts right.
    #[test]
    fn replay_opens_every_round_and_anchors_them() {
        let msgs = vec![
            beat(1, "Boblin", "Stinky", swing_miss(), false),
            beat(2, "Boblin", "Stinky", swing_kill(), true),
            ended(CombatResult::Victory {
                victors: vec![cref("Boblin")],
            }),
        ];
        let sections = replay_sections(&msgs);
        assert_eq!(sections.len(), 1, "one fight group");
        let fight = &sections[0];
        assert_eq!(fight["id"].as_str(), Some("f1"));
        assert_eq!(fight["title"].as_str(), Some("Boblin vs Stinky"));
        assert_eq!(
            fight["result_short"].as_str(),
            Some("Boblin wins the fight")
        );
        assert_eq!(fight["rounds"].as_array().map(|a| a.len()), Some(2));
        let card = fight["card"].as_str().unwrap();
        // Both rounds open — replay inspects, the timeline down-ranks.
        assert!(card.contains(r#"id="f1-r1" open"#), "r1 open: {card}");
        assert!(card.contains(r#"id="f1-r2" open"#), "r2 open: {card}");

        let auth = crate::templates::AuthState::Guest {
            csrf_token: "csrf".into(),
        };
        let mut ctx = crate::templates::tera_engine::base_context("Fight replay", &auth);
        ctx.insert("game_id", "g");
        ctx.insert("fights", &sections);
        let html = crate::templates::tera_engine::render("replay.html", &ctx);
        assert!(html.contains(r#"id="f1""#), "fight section: {html}");
        assert!(html.contains("href=\"#f1-r2\""), "round scrub link");
    }

    /// Stream order: a non-combat message closes a fight; the next run is
    /// its own section, and the timeline card keeps its position.
    #[test]
    fn replay_lists_fights_in_stream_order() {
        let plain = GameMessage::new(
            MessageSource::Game("g".into()),
            1,
            Phase::DAY_START,
            1,
            0,
            "game:g".into(),
            "someone fell".into(),
            MessagePayload::CharacterBledOut {
                character: CharacterRef {
                    identifier: "c".into(),
                    name: "C".into(),
                },
            },
        );
        let msgs = vec![
            beat(1, "A", "B", swing_miss(), false),
            ended(CombatResult::Draw),
            plain,
            beat(1, "D", "E", swing_miss(), false),
        ];
        let sections = replay_sections(&msgs);
        assert_eq!(sections.len(), 2, "flushed at the plain message");
        assert_eq!(sections[0]["title"].as_str(), Some("A vs B"));
        assert_eq!(
            sections[0]["result_short"].as_str(),
            Some("A draw — they each break off")
        );
        assert_eq!(sections[1]["id"].as_str(), Some("f2"));
        assert_eq!(
            sections[1]["result_short"].as_str(),
            Some("fight in progress…")
        );
        // Timeline order unchanged: the fight card lands before the plain
        // message that closed it.
        let html = render_event_cards(&msgs);
        let card_at = html.find("A vs B").expect("fight card");
        let plain_at = html.find("someone fell").expect("plain card");
        assert!(card_at < plain_at, "card before closer: {html}");
    }

    fn killed(victim: &str) -> GameMessage {
        GameMessage::new(
            MessageSource::Game("g".into()),
            2,
            Phase::DAY_START,
            5,
            10,
            "game:g".into(),
            String::new(),
            MessagePayload::CharacterKilled {
                victim: cref(victim),
                killer: Some(cref("Boblin")),
                cause: shared::afflictions::DeathCause::Combat,
            },
        )
    }

    fn found(who: &str, item: &str) -> GameMessage {
        GameMessage::new(
            MessageSource::Game("g".into()),
            2,
            Phase::DAY_START,
            5,
            11,
            "game:g".into(),
            String::new(),
            MessagePayload::ItemFound {
                character: cref(who),
                item: shared::messages::ItemRef {
                    identifier: "i1".into(),
                    name: item.into(),
                },
                area: shared::messages::AreaRef {
                    identifier: "a1".into(),
                    name: "Woods".into(),
                },
            },
        )
    }

    fn digest(msgs: &[GameMessage]) -> Vec<serde_json::Value> {
        day_digest_rows(msgs, &std::collections::HashMap::new())
    }

    /// Area events collapse to one row per hazard kind with their
    /// locations merged and deduped — straight from the payload's
    /// `event_name`/`triangle`, never from prose. A legacy row without
    /// those fields falls back to the kind's word and the bare name.
    #[test]
    fn digest_merges_area_events_by_kind() {
        use shared::messages::AreaEventKind;
        let hazard = |tri: u8, name: &str, kind: AreaEventKind, noun: &str| {
            GameMessage::new(
                MessageSource::Game("g".into()),
                2,
                Phase::DAY_START,
                5,
                1,
                "game:g".into(),
                format!("=== ⚠️ A {noun} (triangle {tri}) has occurred in the {name} ==="),
                MessagePayload::AreaEvent {
                    area: shared::messages::AreaRef {
                        identifier: name.into(),
                        name: name.into(),
                    },
                    kind,
                    description: String::new(),
                    event_name: noun.into(),
                    triangle: Some(tri),
                },
            )
        };
        // Legacy row: written before event_name/triangle existed.
        let legacy = GameMessage::new(
            MessageSource::Game("g".into()),
            2,
            Phase::DAY_START,
            6,
            1,
            "game:g".into(),
            "=== ⚠️ A flood has occurred in the Woods ===".into(),
            MessagePayload::AreaEvent {
                area: shared::messages::AreaRef {
                    identifier: "Woods".into(),
                    name: "Woods".into(),
                },
                kind: AreaEventKind::Flood,
                description: String::new(),
                event_name: String::new(),
                triangle: None,
            },
        );
        let msgs = vec![
            hazard(1, "Hub", AreaEventKind::Flood, "flood"),
            hazard(3, "Sector 4", AreaEventKind::Flood, "flood"),
            hazard(1, "Hub", AreaEventKind::Flood, "flood"),
            hazard(1, "Sector 4", AreaEventKind::Earthquake, "earthquake"),
            legacy,
        ];
        let rows = digest(&msgs);
        let areas: Vec<&str> = rows
            .iter()
            .filter(|r| r["kind"] == "area")
            .filter_map(|r| r["lead"].as_str())
            .collect();
        assert_eq!(
            areas,
            vec![
                "Flood in Hub Triangle 1, Sector 4 Triangle 3, and Woods.",
                "Earthquake in Sector 4 Triangle 1.",
            ],
            "{rows:?}"
        );
    }

    /// One fight row carries the run, its beats, and the trailing
    /// death/loot outcome (9j4).
    /// A hazard event between two fragments of one fight neither splits
    /// the fight row nor disappears: the fight merges across it (shared
    /// combatants), the hazard keeps its own row.
    #[test]
    fn digest_keeps_one_fight_row_across_an_area_event() {
        use shared::messages::AreaEventKind;
        let msgs = vec![
            beat(1, "Alice", "Bob", swing_miss(), false),
            GameMessage::new(
                MessageSource::Game("g".into()),
                2,
                Phase::DAY_START,
                5,
                2,
                "game:g".into(),
                "=== ⚠️ A flood (triangle 2) has occurred in the Hub ===".into(),
                MessagePayload::AreaEvent {
                    area: shared::messages::AreaRef {
                        identifier: "Hub".into(),
                        name: "Hub".into(),
                    },
                    kind: AreaEventKind::Flood,
                    description: String::new(),
                    event_name: "flood".into(),
                    triangle: Some(2),
                },
            ),
            beat(2, "Bob", "Alice", swing_kill(), true),
            killed("Alice"),
            ended(CombatResult::Victory {
                victors: vec![cref("Bob")],
            }),
        ];

        let rows = digest(&msgs);
        let fights: Vec<_> = rows.iter().filter(|r| r["kind"] == "fight").collect();
        assert_eq!(fights.len(), 1, "{rows:?}");
        assert_eq!(fights[0]["lead"], "Alice and Bob clash in combat.");
        let areas: Vec<&str> = rows
            .iter()
            .filter(|r| r["kind"] == "area")
            .filter_map(|r| r["lead"].as_str())
            .collect();
        assert_eq!(areas, vec!["Flood in Hub Triangle 2."], "{rows:?}");
        // The death sits inside the fight's span — it rides the fight row.
        assert!(!rows.iter().any(|r| r["kind"] == "death"), "{rows:?}");
    }

    /// A drought death rides the drought row instead of standing alone.
    #[test]
    fn digest_folds_hazard_deaths_into_their_row() {
        use shared::messages::AreaEventKind;
        let msgs = vec![
            GameMessage::new(
                MessageSource::Game("g".into()),
                2,
                Phase::DAY_START,
                5,
                0,
                "game:g".into(),
                "=== ⚠️ A drought (triangle 1) has occurred in Sector 4 ===".into(),
                MessagePayload::AreaEvent {
                    area: shared::messages::AreaRef {
                        identifier: "Sector 4".into(),
                        name: "Sector 4".into(),
                    },
                    kind: AreaEventKind::Hazard,
                    description: String::new(),
                    event_name: "drought".into(),
                    triangle: Some(1),
                },
            ),
            GameMessage::new(
                MessageSource::Character("Rustle".into()),
                2,
                Phase::DAY_START,
                6,
                1,
                "character:Rustle".into(),
                "Rustle on the Candle dies from the drought [Moderate severity, rolled 3]".into(),
                MessagePayload::CharacterKilled {
                    victim: cref("Rustle"),
                    killer: None,
                    cause: shared::afflictions::DeathCause::Dehydration,
                },
            ),
        ];

        let rows = digest(&msgs);
        assert!(!rows.iter().any(|r| r["kind"] == "death"), "{rows:?}");
        let area = rows
            .iter()
            .find(|r| r["kind"] == "area")
            .expect("drought row");
        assert_eq!(area["lead"], "Drought in Sector 4 Triangle 1.");
        let lines: Vec<&str> = area["lines"]
            .as_array()
            .expect("lines")
            .iter()
            .filter_map(|l| l.as_str())
            .collect();
        assert!(
            lines.iter().any(|l| l.contains("dies from the drought")),
            "{lines:?}"
        );
    }

    /// Health events reword to plain speech; debug brackets and
    /// behind-the-scenes parens never reach the summary.
    #[test]
    fn combat_rows_carry_time_winner_and_deaths() {
        let mut msgs = vec![
            joined(1, "Chaz", "side-2"),
            beat(1, "Alice", "Bob", swing_miss(), true),
            killed("Bob"),
            ended(shared::combat_beat::CombatResult::Victory {
                victors: vec![cref("Alice")],
            }),
            // A non-combat line between the two fights.
            killed("Zed"),
            beat(1, "Drew", "Eve", swing_miss(), false),
            ended(shared::combat_beat::CombatResult::Draw),
        ];
        let avatars = std::collections::HashMap::from([(
            "id-Alice".to_string(),
            "/uploads/avatars/alice.png".to_string(),
        )]);

        let html = render_combat_rows(&msgs, &avatars);
        // Two fights: the Alice/Bob one (merged across the kill) and the draw.
        assert_eq!(html.matches("combat-row").count(), 2, "{html}");
        // Winner bold exactly once (the draw carries nobody); the dead grayed.
        assert_eq!(html.matches("is-winner").count(), 1, "{html}");
        assert!(html.contains("is-dead"), "{html}");
        assert!(
            html.contains("Chaz") && html.contains("Alice") && html.contains("Bob"),
            "{html}"
        );
        assert!(html.contains("/uploads/avatars/alice.png"), "{html}");
        assert!(html.contains("combat-time"), "{html}");

        // A day without fights renders no section body.
        msgs.clear();
        assert_eq!(render_combat_rows(&msgs, &avatars), "");
    }

    /// Fighters group into their sides (joiners carry the side, stragglers
    /// take their first beat's role), and the row states the whole-fight
    /// verdict — but only when the fight actually concluded.
    #[test]
    fn combat_rows_group_fighters_into_sides_and_carry_the_outcome() {
        let msgs = vec![
            beat(1, "Alice", "Bob", swing_miss(), true),
            joined(1, "Chaz", "side-1"),
            joined(1, "Drew", "side-2"),
            ended(shared::combat_beat::CombatResult::Victory {
                victors: vec![cref("Alice"), cref("Chaz")],
            }),
        ];
        let html = render_combat_rows(&msgs, &std::collections::HashMap::new());
        let sides: Vec<&str> = html
            .split("combat-side\">")
            .skip(1)
            .map(|s| s.split("</span>").next().unwrap())
            .collect();
        assert_eq!(sides.len(), 2, "{html}");
        assert!(
            sides[0].contains("Alice") && sides[0].contains("Chaz"),
            "{html}"
        );
        assert!(
            sides[1].contains("Bob") && sides[1].contains("Drew"),
            "{html}"
        );
        assert!(html.contains("combat-vs"), "{html}");
        assert!(html.contains("combat-outcome"), "{html}");
        assert!(html.contains("win the fight"), "{html}");
        assert_eq!(html.matches("is-winner").count(), 2, "{html}");

        // An unclosed fight shows its fighters and no verdict.
        let open = vec![beat(1, "Alice", "Bob", swing_miss(), true)];
        let html = render_combat_rows(&open, &std::collections::HashMap::new());
        assert!(html.contains("combat-fighter"), "{html}");
        assert!(!html.contains("combat-outcome"), "{html}");
    }

    #[test]
    fn render_day_summary_rewords_health_and_strips_debug_chaff() {
        let msgs = vec![
            GameMessage::new(
                MessageSource::Game("g".into()),
                2,
                Phase::DAY_START,
                5,
                10,
                "game:g".into(),
                "Hiss on the Lantern's dehydrated worsened: moderate → severe.".into(),
                MessagePayload::AfflictionProgressed {
                    character_id: "c1".into(),
                    affliction: "dehydrated".into(),
                    from_severity: "moderate".into(),
                    to_severity: "severe".into(),
                },
            ),
            GameMessage::new(
                MessageSource::Game("g".into()),
                2,
                Phase::DAY_START,
                5,
                11,
                "game:g".into(),
                "Twitch's wounded cascaded into infected.".into(),
                MessagePayload::AfflictionCascaded {
                    character_id: "c2".into(),
                    from_affliction: "wounded".into(),
                    to_affliction: "infected".into(),
                },
            ),
            GameMessage::new(
                MessageSource::Game("g".into()),
                2,
                Phase::DAY_START,
                5,
                12,
                "game:g".into(),
                "Alice and Bob form an alliance (loyal).".into(),
                MessagePayload::AllianceFormed {
                    members: vec![cref("Alice"), cref("Bob")],
                },
            ),
            GameMessage::new(
                MessageSource::Game("g".into()),
                2,
                Phase::DAY_START,
                5,
                13,
                "game:g".into(),
                "Ticks of the Mud dies from the flood [Moderate severity, rolled 4]".into(),
                MessagePayload::CharacterKilled {
                    victim: cref("Ticks of the Mud"),
                    killer: None,
                    cause: shared::afflictions::DeathCause::Drowning,
                },
            ),
        ];

        let html = render_day_summary(&msgs, &std::collections::HashMap::new());
        assert!(html.contains("<h3>Health</h3>"), "{html}");
        assert!(
            html.contains("Hiss on the Lantern's dehydration becomes severe."),
            "{html}"
        );
        assert!(html.contains("Twitch's wound got infected."), "{html}");
        assert!(html.contains("Alice and Bob form an alliance."), "{html}");
        assert!(!html.contains("(loyal)"), "{html}");
        assert!(!html.contains("[Moderate severity"), "{html}");
        assert!(
            html.contains("Ticks of the Mud dies from the flood"),
            "{html}"
        );
    }

    /// Health events group by event, proposals merge with their
    /// acceptance, deaths share one cause line, and redundant status
    /// copy never reaches the summary.
    #[test]
    fn render_day_summary_groups_health_social_and_shares_death_cause() {
        use shared::afflictions::{DeathCause, HazardKind};
        let cascade = |who: &str, n: u32| {
            GameMessage::new(
                MessageSource::Game("g".into()),
                2,
                Phase::DAY_START,
                5,
                n,
                "game:g".into(),
                format!("{who}'s wounded cascaded into infected."),
                MessagePayload::AfflictionCascaded {
                    character_id: "c".into(),
                    from_affliction: "wounded".into(),
                    to_affliction: "infected".into(),
                },
            )
        };
        let msgs = vec![
            cascade("Alice", 10),
            cascade("Bob", 11),
            cascade("Chaz", 12),
            GameMessage::new(
                MessageSource::Game("g".into()),
                2,
                Phase::DAY_START,
                5,
                13,
                "game:g".into(),
                "Alice proposes an alliance to Bob.".into(),
                MessagePayload::AllianceProposed {
                    proposer: cref("Alice"),
                    target: cref("Bob"),
                },
            ),
            GameMessage::new(
                MessageSource::Game("g".into()),
                2,
                Phase::DAY_START,
                5,
                14,
                "game:g".into(),
                "Alice and Bob form an alliance (loyal).".into(),
                MessagePayload::AllianceFormed {
                    members: vec![cref("Alice"), cref("Bob")],
                },
            ),
            GameMessage::new(
                MessageSource::Game("g".into()),
                2,
                Phase::DAY_START,
                5,
                15,
                "game:g".into(),
                "Of the Forge Stubbornly Weathered is dead!".into(),
                MessagePayload::CharacterKilled {
                    victim: cref("Of the Forge Stubbornly Weathered"),
                    killer: None,
                    cause: DeathCause::Hazard(HazardKind::FallingDebris),
                },
            ),
            GameMessage::new(
                MessageSource::Game("g".into()),
                2,
                Phase::DAY_START,
                5,
                16,
                "game:g".into(),
                "Of the Spark Patiently Whispered dies from healthy".into(),
                MessagePayload::CharacterKilled {
                    victim: cref("Of the Spark Patiently Whispered"),
                    killer: None,
                    cause: DeathCause::Hazard(HazardKind::FallingDebris),
                },
            ),
        ];

        let html = render_day_summary(&msgs, &std::collections::HashMap::new());
        assert!(
            html.contains("Alice's, Bob's, and Chaz's wounds became infected."),
            "{html}"
        );
        assert!(
            html.contains("Alice proposes an alliance and Bob accepts."),
            "{html}"
        );
        assert!(!html.contains("form an alliance"), "{html}");
        assert!(
            html.contains("Of the Forge Stubbornly Weathered and Of the Spark Patiently Whispered"),
            "{html}"
        );
        assert!(
            html.contains("fell to their deaths from a height."),
            "{html}"
        );
        assert!(!html.contains("is dead!"), "{html}");
        assert!(!html.contains("dies from healthy"), "{html}");
    }

    /// A fight the stream never closes shows its beats and nothing else —
    /// never a verdict about progress that is already over.
    #[test]
    fn digest_omits_the_verdict_when_the_stream_has_no_result() {
        let msgs = vec![beat(1, "Alice", "Bob", swing_miss(), false)];

        let rows = digest(&msgs);
        let lines: Vec<&str> = rows
            .iter()
            .filter(|r| r["kind"] == "fight")
            .flat_map(|r| r["lines"].as_array().expect("lines"))
            .filter_map(|l| l.as_str())
            .collect();
        assert!(!lines.is_empty(), "{rows:?}");
        assert!(
            !lines.iter().any(|l| l.contains("in progress")),
            "{lines:?}"
        );
    }

    #[test]
    fn digest_collapses_a_fight_with_its_outcome() {
        let msgs = vec![
            beat(1, "Alice", "Bob", swing_miss(), false),
            beat(2, "Bob", "Alice", swing_kill(), true),
            ended(CombatResult::Victory {
                victors: vec![cref("Bob")],
            }),
            killed("Bob"),
            found("Alice", "Health Pack"),
        ];
        let rows = digest(&msgs);
        assert_eq!(rows.len(), 1, "fight + outcome = one row: {rows:?}");
        let row = &rows[0];
        assert_eq!(row["kind"], "fight");
        assert_eq!(row["lead"], "Alice and Bob clash in combat.");
        let lines: Vec<&str> = row["lines"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|l| l.as_str())
            .collect();
        assert!(lines.iter().any(|l| l.ends_with("dies!")), "{lines:?}");
        assert!(
            lines.iter().any(|l| l.contains("takes")),
            "loot outcome line: {lines:?}"
        );
        assert_eq!(row["avatars"].as_array().map(|a| a.len()), Some(2));
    }

    /// Standalone deaths stay their own rows; combat pass-throughs are
    /// skipped; cluster members merge; the row count never exceeds the cap.
    #[test]
    fn digest_groups_and_caps_row_count() {
        // Loot groups with everything else, movement keeps its own row,
        // and the round-start pass-through never becomes a row.
        let msgs = vec![
            found("Alice", "Bread"),
            found("Bob", "Wine"),
            GameMessage::new(
                MessageSource::Game("g".into()),
                2,
                Phase::DAY_START,
                5,
                12,
                "game:g".into(),
                "Alice slips into the Dell".into(),
                MessagePayload::CharacterMoved {
                    character: cref("Alice"),
                    from: shared::messages::AreaRef {
                        identifier: "a1".into(),
                        name: "Woods".into(),
                    },
                    to: shared::messages::AreaRef {
                        identifier: "a2".into(),
                        name: "Dell".into(),
                    },
                    from_sub: None,
                    to_sub: None,
                },
            ),
            GameMessage::new(
                MessageSource::Game("g".into()),
                2,
                Phase::DAY_START,
                5,
                13,
                "game:g".into(),
                String::new(),
                MessagePayload::CombatRoundStart {
                    combat_id: "c1".into(),
                    round: 1,
                    location: None,
                },
            ),
        ];
        let rows = digest(&msgs);
        assert_eq!(
            rows.len(),
            2,
            "other + movement, round-start skipped: {rows:?}"
        );
        assert_eq!(rows[0]["kind"], "other");
        assert_eq!(rows[0]["lead"], "Elsewhere in the logs.");
        assert_eq!(rows[1]["kind"], "movement");
    }

    /// Twenty-five separate fights blow past the row budget.
    #[test]
    fn digest_caps_rows_and_keeps_the_tail_note() {
        let mut msgs: Vec<GameMessage> = Vec::new();
        for n in 0..25u32 {
            if n > 0 {
                msgs.push(found(&format!("Picker{n}"), "Coin"));
            }
            msgs.push(beat(
                n,
                &format!("A{n}"),
                format!("B{n}").as_str(),
                swing_miss(),
                true,
            ));
        }
        let rows = digest(&msgs);
        assert_eq!(rows.len(), 20, "cap at DIGEST_MAX_ROWS: {rows:?}");
        assert_eq!(rows[19]["kind"], "more");
    }

    /// Standalone deaths, and the wounds of the fallen, read as one row.
    #[test]
    fn digest_groups_standalone_deaths_into_one_row() {
        let msgs = vec![
            killed("Warts"),
            killed("Totter"),
            GameMessage::new(
                MessageSource::Game("g".into()),
                2,
                Phase::DAY_START,
                5,
                11,
                "game:g".into(),
                "Warts was wounded before falling.".into(),
                MessagePayload::CharacterWounded {
                    victim: cref("Warts"),
                    attacker: None,
                    hp_lost: 3,
                },
            ),
            GameMessage::new(
                MessageSource::Game("g".into()),
                2,
                Phase::DAY_START,
                5,
                12,
                "game:g".into(),
                "Alice is bruised.".into(),
                MessagePayload::CharacterWounded {
                    victim: cref("Alice"),
                    attacker: None,
                    hp_lost: 1,
                },
            ),
        ];
        let rows = digest(&msgs);
        assert_eq!(rows.len(), 2, "death row + other row: {rows:?}");
        assert_eq!(rows[0]["kind"], "death");
        assert_eq!(rows[0]["lead"], "Warts and Totter fall.");
        let lines: Vec<&str> = rows[0]["lines"]
            .as_array()
            .expect("death lines")
            .iter()
            .filter_map(|l| l.as_str())
            .collect();
        assert!(lines.contains(&"Warts dies!"), "{lines:?}");
        assert!(lines.contains(&"Totter dies!"), "{lines:?}");
        assert!(
            lines.contains(&"Warts was wounded before falling."),
            "{lines:?}"
        );
        assert_eq!(rows[1]["kind"], "other");
        assert_eq!(rows[1]["lead"], "Elsewhere in the logs.");
        assert_eq!(rows[1]["lines"][0], "Alice is bruised.");
    }

    /// The timeline template compiles and renders the digest section
    /// wired into its context (9j4).
    #[test]
    fn timeline_renders_day_digest_section() {
        let auth = crate::templates::AuthState::Guest {
            csrf_token: "csrf".into(),
        };
        let mut ctx = crate::templates::tera_engine::base_context("Timeline", &auth);
        ctx.insert("game_id", "g");
        ctx.insert("game_name", "Test Game");
        ctx.insert("current_day", &2u32);
        ctx.insert("current_phase", "12");
        ctx.insert("periods", &Vec::<serde_json::Value>::new());
        ctx.insert("filter", "");
        ctx.insert("character_filter", "");
        ctx.insert("characters", &Vec::<serde_json::Value>::new());
        ctx.insert("traits", &Vec::<serde_json::Value>::new());
        ctx.insert("rendered_events", &Vec::<String>::new());
        ctx.insert("selected_day", &2u32);
        ctx.insert("selected_phase", "12");
        ctx.insert("selected_period", &serde_json::Value::Null);
        ctx.insert("filter_options", &Vec::<serde_json::Value>::new());
        ctx.insert(
            "days",
            &[serde_json::json!({"day": 2, "event_count": 3, "is_current": true})],
        );
        ctx.insert("has_events", &false);
        ctx.insert("day_event_count", &3);
        let msgs = vec![
            beat(1, "Alice", "Bob", swing_miss(), false),
            killed("Bob"),
            ended(CombatResult::Victory {
                victors: vec![cref("Alice")],
            }),
        ];
        let digest_html = render_day_summary(&msgs, &std::collections::HashMap::new());
        ctx.insert("day_digest_html", &digest_html);
        ctx.insert("digest_day", &2u32);
        let html = crate::templates::tera_engine::render("timeline.html", &ctx);
        assert!(html.contains("Day 2 in brief"), "digest head: {html}");
        assert!(
            html.contains("<mark>Alice and Bob</mark>"),
            "digest dt: {html}"
        );
        assert!(html.contains("Bob dies!"), "digest beat line: {html}");
        assert!(html.contains("<details"), "fight disclosure: {html}");
    }

    /// The rendered summary lists every beat and folds long lists behind
    /// `+N more` disclosures — nothing is elided (art/summary-example.html).
    #[test]
    fn forecast_spans_phases_and_falls_back_for_legacy_rows() {
        use shared::messages::{AreaEventKind, AreaRef, MessagePayload, Phase};
        let hub = AreaRef {
            identifier: "a1".into(),
            name: "Hub".into(),
        };
        let mk = |phase: &str, triangle: Option<u8>, name: &str, kind: AreaEventKind| {
            GameMessage::new(
                shared::messages::MessageSource::Game("g".into()),
                2,
                phase.parse::<Phase>().unwrap(),
                1,
                0,
                "game:g".into(),
                String::new(),
                MessagePayload::AreaEvent {
                    area: hub.clone(),
                    kind,
                    event_name: name.into(),
                    triangle,
                    description: String::new(),
                },
            )
        };
        let msgs = vec![
            mk("10", Some(5), "heatwave", AreaEventKind::Hazard),
            mk("12", Some(5), "heatwave", AreaEventKind::Hazard),
            mk("14", Some(5), "heatwave", AreaEventKind::Hazard),
            mk("04", None, "", AreaEventKind::Flood),
        ];
        let rows = forecast_rows(&msgs);
        assert_eq!(rows.len(), 2, "same place+kind dedupes: {rows:?}");
        assert_eq!(forecast_line(&rows[0]), "Hub: Flood from 04");
        assert_eq!(
            forecast_line(&rows[1]),
            "Hub, Triangle 5: Heatwave from 10 to 14"
        );
    }

    #[test]
    fn forecast_gantt_draws_rows_bars_and_overlapping_lanes() {
        use shared::messages::{AreaEventKind, AreaRef, MessagePayload, Phase};
        let hub = AreaRef {
            identifier: "a1".into(),
            name: "Hub".into(),
        };
        let mk = |phase: &str, triangle: Option<u8>, name: &str, kind: AreaEventKind| {
            GameMessage::new(
                shared::messages::MessageSource::Game("g".into()),
                2,
                phase.parse::<Phase>().unwrap(),
                1,
                0,
                "game:g".into(),
                String::new(),
                MessagePayload::AreaEvent {
                    area: hub.clone(),
                    kind,
                    event_name: name.into(),
                    triangle,
                    description: String::new(),
                },
            )
        };
        let msgs = vec![
            mk("12", Some(3), "wildfire", AreaEventKind::Fire),
            mk("10", Some(3), "heatwave", AreaEventKind::Hazard),
            mk("14", Some(3), "heatwave", AreaEventKind::Hazard),
            mk("04", None, "flood", AreaEventKind::Flood),
        ];
        let html = forecast_gantt(
            &forecast_rows(&msgs),
            &[("a1".into(), "Hub".into()), ("a2".into(), "Woods".into())],
        );
        // sector row with a disclosure; triangles folded underneath
        assert!(html.contains("gantt-sector"), "{html}");
        assert!(html.contains("<details"), "{html}");
        assert!(html.contains("Hub, Triangle 3"), "{html}");
        assert!(html.contains(">Hub</div>"), "{html}");
        // quiet sectors still show, subdued
        assert!(html.contains("gantt-row is-quiet"), "{html}");
        assert!(html.contains(">Woods</div>"), "{html}");
        // axis runs 06..04
        assert!(html.contains(">06<") && html.contains(">04<"), "{html}");
        // coloured bars carry the full line as tooltip
        assert!(html.contains("fc-fire"), "{html}");
        assert!(html.contains("fc-hazard"), "{html}");
        assert!(
            html.contains("title=\"Hub, Triangle 3: Heatwave from 10 to 14\""),
            "{html}"
        );
        // the sector line merges its triangles: wildfire shows once
        assert!(html.contains("title=\"Hub: Wildfire from 12\""), "{html}");
        // overlapping spans: front bar shorter (lane1 -> 68%) and the
        // wide heatwave span keeps its exact geometry
        assert!(html.contains("height:68%"), "{html}");
        assert!(html.contains("left:16.67%;width:25.00%"), "{html}");
        // labels ride in the key, not beside the bars
        assert!(!html.contains("gantt-bar-name"), "{html}");
        let key = forecast_key(&forecast_rows(&msgs));
        assert!(key.contains("fc-fire") && key.contains("Fire"), "{key}");
    }

    #[test]
    fn render_day_summary_keeps_every_beat_and_folds_long_lists() {
        let msgs = vec![
            killed("V0"),
            killed("V1"),
            killed("V2"),
            killed("V3"),
            killed("V4"),
            // A stray wound on a survivor rides the injuries section —
            // placed before the fight so the fight's trailing-outcome
            // window doesn't swallow it.
            GameMessage::new(
                MessageSource::Game("g".into()),
                2,
                Phase::DAY_START,
                5,
                15,
                "game:g".into(),
                "Cleo is bruised.".into(),
                MessagePayload::CharacterWounded {
                    victim: cref("Cleo"),
                    attacker: None,
                    hp_lost: 1,
                },
            ),
            beat(1, "A1", "B1", swing_miss(), false),
            beat(2, "A2", "B2", swing_miss(), false),
            beat(3, "A3", "B3", swing_miss(), false),
            beat(4, "A4", "B4", swing_miss(), false),
            ended(CombatResult::Draw),
        ];
        let html = render_day_summary(&msgs, &std::collections::HashMap::new());
        for n in 1..=4 {
            assert!(
                html.contains(&format!("A{n} beat content")),
                "beat {n}: {html}"
            );
        }
        assert!(html.contains(r#"class="combat-details""#), "{html}");
        assert!(html.contains("<h3>Deaths</h3>"), "{html}");
        assert!(
            html.contains("V0, V1, V2, V3, and V4</mark> fall."),
            "death lead: {html}"
        );
        assert!(html.contains("+2 more"), "folded death lines: {html}");
        assert!(html.contains("<h3>Injuries</h3>"), "{html}");
        assert!(html.contains("Cleo is bruised."), "{html}");
    }

    /// Everyone who moved to the same place reads as one movement line
    /// (art/summary-example.html: four goblins, one destination, one li).
    #[test]
    fn render_day_summary_groups_movement_by_destination() {
        let moved = |who: &str, n: u32| {
            GameMessage::new(
                MessageSource::Game("g".into()),
                2,
                Phase::DAY_START,
                5,
                n,
                "game:g".into(),
                format!("{who} slips into the Dell"),
                MessagePayload::CharacterMoved {
                    character: cref(who),
                    from: shared::messages::AreaRef {
                        identifier: "a1".into(),
                        name: "Woods".into(),
                    },
                    to: shared::messages::AreaRef {
                        identifier: "a2".into(),
                        name: "Dell".into(),
                    },
                    from_sub: None,
                    to_sub: None,
                },
            )
        };
        let msgs = vec![moved("Alice", 1), moved("Bob", 2)];
        let html = render_day_summary(&msgs, &std::collections::HashMap::new());
        assert!(html.contains("<h3>Movement</h3>"), "{html}");
        assert!(
            html.contains("<mark>Alice and Bob</mark> move to Dell."),
            "grouped move line: {html}"
        );
        assert_eq!(
            html.matches("<li>").count(),
            1,
            "one li for both moves: {html}"
        );
    }

    /// One fight fragmented by a death, a flee line and the terminal
    /// result collapses to a single row (9j4 follow-up).
    #[test]
    fn digest_merges_fragments_of_one_fight() {
        let flee = GameMessage::new(
            MessageSource::Game("g".into()),
            2,
            Phase::DAY_START,
            5,
            14,
            "game:g".into(),
            "Chaz flees the fight to sub-tile 3!".into(),
            MessagePayload::SanityBreak {
                character: cref("Chaz"),
            },
        );
        let msgs = vec![
            beat(1, "Alice", "Bob", swing_miss(), false),
            killed("Bob"),
            flee,
            ended(CombatResult::Victory {
                victors: vec![cref("Bob")],
            }),
        ];
        let rows = digest(&msgs);
        assert_eq!(rows.len(), 1, "one fragmented fight = one row: {rows:?}");
        assert_eq!(rows[0]["kind"], "fight");
        assert_eq!(rows[0]["lead"], "Alice, Bob, and Chaz clash in combat.");
        let lines: Vec<&str> = rows[0]["lines"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|l| l.as_str())
            .collect();
        assert!(lines.iter().any(|l| l.ends_with("dies!")), "{lines:?}");
        assert!(lines.iter().any(|l| l.contains("flees")), "{lines:?}");
    }

    fn ended(result: CombatResult) -> GameMessage {
        GameMessage::new(
            MessageSource::Game("g".into()),
            2,
            Phase::DAY_START,
            5,
            9,
            "game:g".into(),
            "fight over".into(),
            MessagePayload::CombatEnded {
                combat_id: "c1".into(),
                result,
                location: None,
            },
        )
    }

    #[test]
    fn combat_beats_collapse_into_one_grouped_card() {
        let msgs = vec![
            beat(1, "Boblin", "Stinky", swing_miss(), false),
            beat(1, "Stinky", "Boblin", swing_miss(), false),
            beat(2, "Boblin", "Stinky", swing_kill(), true),
            ended(CombatResult::Victory {
                victors: vec![cref("Boblin")],
            }),
        ];
        let html = render_event_cards(&msgs);
        // One card, titled, with the result in the header.
        assert_eq!(
            html.matches("event-card combat").count(),
            1,
            "single card: {html}"
        );
        assert!(html.contains("Boblin vs Stinky"), "title: {html}");
        assert!(html.contains("Boblin wins the fight"), "result: {html}");
        assert!(html.contains("Round 1"), "round 1: {html}");
        assert!(html.contains("Round 2"), "round 2: {html}");
        // Ordinary round collapsed, significant round expanded.
        assert!(
            html.contains(r#"<details class="combat-rounds">"#),
            "closed: {html}"
        );
        assert!(
            html.contains(r#"<details class="combat-rounds" open>"#),
            "open: {html}"
        );
        // Kill beat renders prominent (bold), miss beats in the ordinary list.
        assert!(
            html.contains("<strong>Boblin beat content</strong>"),
            "kill bold: {html}"
        );
        assert!(
            html.contains(r#"<ul class="beats-ordinary">"#),
            "ordinary: {html}"
        );
    }

    #[test]
    fn combat_card_interleaves_with_plain_cards() {
        let plain = GameMessage::new(
            MessageSource::Game("g".into()),
            2,
            Phase::DAY_START,
            4,
            0,
            "game:g".into(),
            "someone foraged".into(),
            MessagePayload::Foraged {
                character: cref("Boblin"),
                area: shared::messages::AreaRef {
                    identifier: "a1".into(),
                    name: "Woods".into(),
                },
                success: true,
                debt_recovered: 0,
            },
        );
        let msgs = vec![
            plain,
            beat(1, "Boblin", "Stinky", swing_kill(), true),
            ended(CombatResult::Victory {
                victors: vec![cref("Boblin")],
            }),
        ];
        let html = render_event_cards(&msgs);
        assert!(html.contains("someone foraged"), "plain card: {html}");
        assert!(html.contains("event-card combat"), "combat card: {html}");
        // Plain card comes first.
        assert!(html.find("someone foraged").unwrap() < html.find("Boblin vs Stinky").unwrap());
    }

    #[test]
    fn combat_result_variants_render() {
        for (result, expected) in [
            (
                CombatResult::Victory {
                    victors: vec![cref("Boblin")],
                },
                "Boblin wins the fight",
            ),
            (
                CombatResult::Victory {
                    victors: vec![cref("Boblin"), cref("Stinky")],
                },
                // Tera escapes the joiner: raw "&" becomes "&amp;".
                "Boblin &amp; Stinky win the fight",
            ),
            (CombatResult::Draw, "A draw"),
        ] {
            let html = render_event_cards(&[ended(result)]);
            assert!(html.contains(expected), "expected {expected:?} in {html}");
        }
    }

    #[test]
    fn combat_ongoing_fight_renders_placeholder_result() {
        let html = render_event_cards(&[beat(1, "Boblin", "Stinky", swing_miss(), false)]);
        assert!(html.contains("fight in progress"), "{html}");
    }

    fn joined(round: u32, name: &str, side: &str) -> GameMessage {
        GameMessage::new(
            MessageSource::Game("g".into()),
            2,
            Phase::DAY_START,
            5,
            round,
            "game:g".into(),
            format!("{name} joins the fight!"),
            MessagePayload::CombatJoined {
                combat_id: "c1".into(),
                character: cref(name),
                side: side.into(),
                round,
            },
        )
    }

    #[test]
    fn combat_joined_stays_inside_the_fight_card() {
        let msgs = vec![
            beat(1, "Boblin", "Stinky", swing_miss(), false),
            joined(2, "Carol", "side-1"),
            beat(2, "Boblin", "Stinky", swing_miss(), false),
            ended(CombatResult::Victory {
                victors: vec![cref("Boblin")],
            }),
        ];
        let html = render_event_cards(&msgs);
        assert_eq!(
            html.matches("event-card combat").count(),
            1,
            "join must not split the fight card: {html}"
        );
        assert!(html.contains("Carol joins the fight"), "join line: {html}");
        assert!(
            html.contains("<span class=\"kind-chip\">Boblin, Carol</span>"),
            "first chip: {html}"
        );
        assert!(
            html.contains("<span class=\"kind-chip\">vs Stinky</span>"),
            "second chip: {html}"
        );
        assert!(!html.contains("side-1"), "wire jargon leaked: {html}");
    }

    #[test]
    fn combat_card_without_beats_renders_joins_and_placeholder() {
        let html = render_event_cards(&[joined(1, "Carol", "side-2")]);
        assert_eq!(html.matches("event-card combat").count(), 1, "{html}");
        assert!(html.contains("fight in progress"), "{html}");
        assert!(
            html.contains("<span class=\"kind-chip\">Carol</span>"),
            "{html}"
        );
        assert!(!html.contains("side-2"), "wire jargon leaked: {html}");
    }

    #[test]
    fn combat_names_are_escaped_in_card() {
        let evil = "<script>".to_string();
        let b = beat(1, &evil, "Stinky", swing_kill(), true);
        let html = render_event_cards(&[b]);
        assert!(!html.contains("<script>"), "unescaped: {html}");
        assert!(html.contains("&lt;script&gt;"), "escaped: {html}");
    }
}

/// Trait display on the two surfaces (spec §10.7): the character sheet's
/// trait panel and the timeline's per-character trait include.
#[cfg(test)]
mod trait_panel_tests {
    use super::*;
    use characters::traits::Trait;

    fn sheet_character() -> characters::Character {
        let mut character = characters::Character::new("Stinky".into(), None, None);
        character.traits = vec![
            Trait::Tough,
            Trait::Asthmatic,
            Trait::Nearsighted,
            Trait::Friendly,
        ];
        character
    }

    #[test]
    fn character_detail_shows_kind_tags_and_effect_lines() {
        let html = render_character_detail(&sheet_character(), "g");
        assert!(html.contains(">Boon<"), "tough tag missing: {html}");
        assert!(
            html.contains("+20% toughness"),
            "tough effect missing: {html}"
        );
        assert!(html.contains(">Curse<"), "curse tag missing: {html}");
        assert!(html.contains("-15% max stamina"), "asthmatic: {html}");
        assert!(html.contains("-25% perception"), "nearsighted: {html}");
        // Personality: name only — no kind tag, no effect lines.
        assert!(html.contains("friendly"), "personality name: {html}");
        assert!(!html.contains("Personality"), "kind leaked: {html}");
        assert!(
            !html.contains("steers decisions"),
            "personality effects: {html}"
        );
    }

    #[test]
    fn trait_panel_escapes_hostile_names_and_phrases() {
        // Trait names are enum labels today, but flavor text can arrive
        // from elsewhere — the partial must rely on Tera autoescape.
        let hostile = characters::traits::TraitView {
            name: "<script>alert(1)</script>".into(),
            kind_tag: Some("Curse".into()),
            effect_lines: vec!["<b>−25% movement</b>".into()],
            games_remaining: None,
        };
        let mut ctx = tera::Context::new();
        ctx.insert("traits", &[hostile]);
        let html = crate::templates::tera_engine::render("trait_list.html", &ctx);
        assert!(!html.contains("<script>"), "unescaped: {html}");
        assert!(html.contains("&lt;script&gt;"), "escaped: {html}");
        assert!(!html.contains("<b>"), "unescaped phrase: {html}");
        assert!(html.contains("&lt;b&gt;"), "escaped phrase: {html}");
    }

    #[test]
    fn trait_panel_shows_games_left_for_temporary_traits() {
        use std::collections::BTreeMap;
        let traits = vec![
            characters::traits::Trait::Asthmatic,
            characters::traits::Trait::Friendly,
        ];
        let mut temporary = BTreeMap::new();
        temporary.insert(characters::traits::Trait::Asthmatic, 2u32);

        let html = render_trait_panel(&traits, &temporary);
        assert!(html.contains("2 games left"), "{html}");
        // One countdown per temporary trait only.
        assert_eq!(html.matches("games left").count(), 1, "{html}");

        // Singular at one game.
        temporary.insert(characters::traits::Trait::Asthmatic, 1u32);
        let html = render_trait_panel(&traits, &temporary);
        assert!(html.contains("1 game left"), "{html}");

        // All-permanent panel carries no countdown.
        let html = render_trait_panel(&traits, &BTreeMap::new());
        assert!(!html.contains("game left"), "{html}");
    }

    #[test]
    fn trait_views_from_persisted_row_and_garbage() {
        let row = serde_json::json!({ "name": "Stinky", "traits": ["Asthmatic", "Tough"] });
        let views = trait_views_from_row(&row);
        assert_eq!(views.len(), 2);
        assert_eq!(views[0].name, "asthmatic");
        assert_eq!(views[0].effect_lines, vec!["-15% max stamina"]);
        assert_eq!(views[1].kind_tag.as_deref(), Some("Boon"));

        // Missing or unknown fields degrade to no traits, no page failure.
        assert!(trait_views_from_row(&serde_json::json!({"name": "x"})).is_empty());
        assert!(
            trait_views_from_row(&serde_json::json!({"traits": ["NotATrait"]})).is_empty(),
            "unknown variant must degrade quietly"
        );

        // A row's temporary_traits map attaches the games-left countdown
        // to exactly the matching views; permanent traits stay None.
        let row = serde_json::json!({
            "name": "Stinky",
            "traits": ["Asthmatic", "Tough"],
            "temporary_traits": { "Tough": 2 }
        });
        let views = trait_views_from_row(&row);
        assert_eq!(
            views[0].games_remaining, None,
            "asthmatic is permanent here"
        );
        assert_eq!(views[1].games_remaining, Some(2), "tough has 2 games left");

        // Garbage durations degrade to permanent, not a page failure.
        let row = serde_json::json!({
            "traits": ["Tough"],
            "temporary_traits": { "Tough": "many" }
        });
        assert_eq!(trait_views_from_row(&row)[0].games_remaining, None);
    }
}
