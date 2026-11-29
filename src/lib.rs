//! Auto-Fish — авторыбалка для Horizon.
//!
//! Присяд (снижение) переключает режим. Пока режим включён и в руке удочка, мод сам
//! забрасывает, ждёт поклёвку по звуку `minecraft:entity.fishing_bobber.splash`
//! и подсекает, после чего забрасывает снова.
//!
//! Всё живёт на клиенте: звук поклёвки слышит клиент, а нажатия удочки мод отдаёт
//! через обычную клавишу `key.use`, поэтому сервер видит обычную игру руками.
use mod_api::{
    self, ClientHost, ClientTickPreEvent, DrawContext, GuiLayer, GuiLayerDrawEvent,
    GuiLayerPlacement, Hand, Hooks, Host, LoopContext, PlaySoundEvent, RegistrationContext,
    RegisterGuiLayersEvent, SoundPlay,
};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed};

/// Звук, который ванильный боббер играет ровно в момент поклёвки.
const BITE_SOUND: &str = "minecraft:entity.fishing_bobber.splash";
/// Что должно быть в руке.
const ROD: &str = "minecraft:fishing_rod";
/// Насколько далеко от игрока может быть своя поклёвка: чужой боббер слышно тоже,
/// а свой всегда рядом — удочка не забрасывается дальше ~35 блоков.
const BITE_RANGE: f64 = 48.0;

const IDLE: u32 = 0;
const CASTING: u32 = 1;
const WAITING: u32 = 2;
const REELING: u32 = 3;

/// Клиентские тики с момента запуска мода: по ним считаются задержки.
static TICKS: AtomicU64 = AtomicU64::new(0);
/// Растёт на каждый услышанный звук поклёвки.
static BITES: AtomicU64 = AtomicU64::new(0);
/// Последняя поклёвка, которую мод уже обработал.
static SEEN_BITE: AtomicU64 = AtomicU64::new(0);
/// Где прозвучала последняя поклёвка (биты f64).
static BITE_AT: [AtomicU64; 3] = [AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0)];
static ARMED: AtomicBool = AtomicBool::new(false);
static SNEAK_WAS_DOWN: AtomicBool = AtomicBool::new(false);
static PHASE: AtomicU32 = AtomicU32::new(IDLE);
/// Тик, на котором пора действовать.
static WAKE: AtomicU64 = AtomicU64::new(0);
/// Слой HUD, на котором мод рисует уведомление о переключении.
const NOTICE_LAYER: &str = "auto_fish:notice";
/// Сколько тиков висит уведомление (50 тиков — 2,5 секунды).
const NOTICE_TICKS: u64 = 50;
/// До какого тика показывать уведомление.
static NOTICE_UNTIL: AtomicU64 = AtomicU64::new(0);
/// Что писать в уведомлении: включён режим или выключен.
static NOTICE_ON: AtomicBool = AtomicBool::new(false);

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    /// Свой слой на HUD: над всем остальным, чтобы уведомление было видно всегда.
    fn register_gui_layers(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterGuiLayersEvent<'_>,
    ) {
        event.layers.push(GuiLayer {
            id: NOTICE_LAYER.to_string(),
            placement: GuiLayerPlacement::AboveAll,
        });
    }

    /// Уведомление о переключении: плашка с ON или OFF, гаснет сама.
    fn gui_layer_draw(&self, _: &dyn ClientHost, event: &mut GuiLayerDrawEvent<'_>) {
        if event.layer != NOTICE_LAYER {
            return;
        }
        let now = TICKS.load(Relaxed);
        let until = NOTICE_UNTIL.load(Relaxed);
        if now >= until {
            return;
        }
        draw_notice(event.draw, until - now, NOTICE_ON.load(Relaxed));
    }

    /// Звук поклёвки — единственный сигнал, который клиенту отдают без серверных хуков.
    fn play_sound(&self, _: &dyn LoopContext, event: &mut PlaySoundEvent<'_>) {
        if !event.starting || event.original.identifier != BITE_SOUND {
            return;
        }
        let at = event.original.position;
        for (slot, value) in BITE_AT.iter().zip(at) {
            slot.store(value.to_bits(), Relaxed);
        }
        BITES.fetch_add(1, Relaxed);
    }

    fn client_tick_pre(&self, host: &mut dyn ClientHost, _: &mut ClientTickPreEvent) {
        let now = TICKS.fetch_add(1, Relaxed) + 1;

        // Присяд с удочкой в руке переключает режим, по фронту нажатия: удержание
        // ничего не дёргает, а обычный присяд без удочки остаётся обычным присядом.
        let sneak = host
            .mapping("key.sneak")
            .ok()
            .flatten()
            .is_some_and(|mapping| mapping.down);
        let was_down = SNEAK_WAS_DOWN.swap(sneak, Relaxed);
        if sneak && !was_down && host.playing() && holding_rod(host) {
            toggle(host);
        }
        if !ARMED.load(Relaxed) || !host.playing() {
            return;
        }

        // Удочки в руке нет — авторыбалке нечего делать, но режим не снимаем:
        // взял удочку обратно, и всё продолжается.
        if !holding_rod(host) {
            reset();
            return;
        }

        match PHASE.load(Relaxed) {
            IDLE => {
                if now >= WAKE.load(Relaxed) && click_use(host) {
                    PHASE.store(CASTING, Relaxed);
                    WAKE.store(now + 20, Relaxed);
                }
            }
            CASTING => {
                if now >= WAKE.load(Relaxed) {
                    PHASE.store(WAITING, Relaxed);
                    // Минута без поклёвки — боббер, видимо, не на воде: перезаброс.
                    WAKE.store(now + 1200, Relaxed);
                }
            }
            WAITING => {
                let bites = BITES.load(Relaxed);
                if bites != SEEN_BITE.load(Relaxed) {
                    SEEN_BITE.store(bites, Relaxed);
                    if bite_is_near(host) {
                        PHASE.store(REELING, Relaxed);
                        // Подсечка не строго по такту: 2..5 тиков, как рука человека.
                        WAKE.store(now + 2 + now % 4, Relaxed);
                        return;
                    }
                    // Чужая поклёвка: ждём дальше, срок не продлеваем.
                }
                if now >= WAKE.load(Relaxed) {
                    click_use(host);
                    PHASE.store(IDLE, Relaxed);
                    WAKE.store(now + 15 + now % 10, Relaxed);
                }
            }
            _ => {
                if now >= WAKE.load(Relaxed) {
                    click_use(host);
                    PHASE.store(IDLE, Relaxed);
                    WAKE.store(now + 6 + now % 8, Relaxed);
                }
            }
        }
    }
}

fn toggle(host: &mut dyn ClientHost) {
    let on = !ARMED.load(Relaxed);
    ARMED.store(on, Relaxed);
    reset();
    if on {
        // Свежие поклёвки не считаем: первая после включения должна быть настоящей.
        SEEN_BITE.store(BITES.load(Relaxed), Relaxed);
    }
    // Отклик на переключение: плашка на экране и местный звук, который слышит
    // только владелец. Сервер про мод не знает.
    NOTICE_ON.store(on, Relaxed);
    NOTICE_UNTIL.store(TICKS.load(Relaxed) + NOTICE_TICKS, Relaxed);
    let cue = if on {
        SoundPlay::ui("minecraft:block.note_block.pling")
    } else {
        SoundPlay::ui("minecraft:block.note_block.bass")
    };
    let _ = host.play_local_sound(&cue, 0);
}

/// Плашка с состоянием режима: появляется, висит и гаснет, не перекрывая игру.
fn draw_notice(draw: &mut dyn DrawContext, left: u64, on: bool) {
    // Разгорается за 4 тика, гаснет за 12.
    let elapsed = NOTICE_TICKS.saturating_sub(left);
    let mut alpha = 255u64;
    if elapsed < 4 {
        alpha = alpha * elapsed / 4;
    }
    if left < 12 {
        alpha = alpha * left / 12;
    }
    let alpha = alpha as u32;
    if alpha == 0 {
        return;
    }

    let (label, accent) = if on {
        ("Auto-Fish: ON", 0x55_FF_55)
    } else {
        ("Auto-Fish: OFF", 0xFF_55_55)
    };

    let size = draw.size();
    let text_w = draw.text_width(label);
    let box_w = text_w + 28.0;
    let box_h = 22.0;
    let x = ((size[0] - box_w) * 0.5).round();
    let y = (size[1] * 0.28).round();

    // Подложка, полоска цвета режима сверху и сам текст с тенью.
    draw.fill([x, y, box_w, box_h], with_alpha(0x00_00_00, alpha * 3 / 5));
    draw.fill([x, y, box_w, 2.0], with_alpha(accent, alpha));
    draw.text(
        label,
        [x + (box_w - text_w) * 0.5, y + 7.0],
        with_alpha(0xFF_FF_FF, alpha),
        true,
    );
}

fn with_alpha(rgb: u32, alpha: u32) -> u32 {
    (alpha.min(255) << 24) | (rgb & 0x00FF_FFFF)
}

fn reset() {
    PHASE.store(IDLE, Relaxed);
    WAKE.store(0, Relaxed);
}

fn click_use(host: &mut dyn ClientHost) -> bool {
    host.click_mapping("key.use").is_ok()
}

/// Своя ли это поклёвка: свой боббер висит рядом с игроком, чужой — где-то ещё.
fn bite_is_near(host: &dyn ClientHost) -> bool {
    let Some(player) = host.local_player() else {
        return false;
    };
    let Some(eye) = player.entity().eye_position(host) else {
        return false;
    };
    let bite = [
        f64::from_bits(BITE_AT[0].load(Relaxed)),
        f64::from_bits(BITE_AT[1].load(Relaxed)),
        f64::from_bits(BITE_AT[2].load(Relaxed)),
    ];
    let dx = bite[0] - eye[0];
    let dy = bite[1] - eye[1];
    let dz = bite[2] - eye[2];
    dx * dx + dy * dy + dz * dz <= BITE_RANGE * BITE_RANGE
}

fn holding_rod(host: &dyn ClientHost) -> bool {
    let Some(player) = host.local_player() else {
        return false;
    };
    let Some(living) = host.living(player.entity()) else {
        return false;
    };
    let Some(stack) = living.hand_item(host, Hand::Main) else {
        return false;
    };
    stack.item().id(host as &dyn Host) == ROD
}
