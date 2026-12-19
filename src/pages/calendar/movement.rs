use super::*;
use serde::Deserialize;

#[derive(Deserialize)]
struct DropTarget {
    key: String,
    date: NaiveDate,
    over: Option<String>,
}

pub(super) const SHORTCUTS: &str = "Alt+ArrowLeft Alt+ArrowRight Alt+ArrowUp Alt+ArrowDown";

impl Acara {
    pub(super) fn paper(&self) -> Option<String> {
        (self.id != 0).then(|| format!("event-{}-{}", self.kelas, self.id))
    }

    fn identity(&self) -> (u8, Id) {
        match self.source {
            AgendaItem::Task(id) => (0, id),
            AgendaItem::Material(id) => (1, id),
            AgendaItem::Event(id) => (2, id),
        }
    }

    pub(super) fn drag_key(&self) -> String {
        let (kind, id) = self.identity();
        format!("{}-{kind}-{id}", self.kelas)
    }

    pub(super) fn position(&self) -> Vec<u8> {
        if !self.order.is_empty() {
            return self.order.clone();
        }
        // Big-endian keys sort by time, then by stable identity. An explicit
        // position can be inserted between two coincident deadlines.
        let (kind, id) = self.identity();
        let mut key = self.waktu.to_be_bytes().to_vec();
        key.extend(self.kelas.to_be_bytes());
        key.push(kind);
        key.extend(id.to_be_bytes());
        key.push(128);
        key
    }
}

// Only the moved card receives a new key. Neighbours can belong to another
// owner, or be invisible to some students. Never write to those records.
fn between(left: &[u8], right: &[u8]) -> Option<Vec<u8>> {
    if !right.is_empty() && left >= right {
        return None;
    }
    let mut key = Vec::new();
    let mut bounded = !right.is_empty();
    for i in 0..128 {
        let low = left.get(i).copied().unwrap_or(0);
        let high = if bounded {
            right.get(i).copied().unwrap_or(255)
        } else {
            255
        };
        if high - low > 1 {
            key.push(low.midpoint(high));
            return Some(key);
        }
        key.push(low);
        bounded &= low == high;
    }
    None
}

fn new_order(day: &[&Acara], source: &Acara, over: &str) -> Option<Vec<u8>> {
    let index = day.iter().position(|e| e.drag_key() == over)?;
    let remaining = day
        .iter()
        .filter(|e| e.kelas != source.kelas || e.source != source.source)
        .collect::<Vec<_>>();
    let left = index
        .checked_sub(1)
        .and_then(|i| remaining.get(i))
        .map(|e| e.position())
        .unwrap_or_default();
    let right = remaining
        .get(index)
        .map(|e| e.position())
        .unwrap_or_default();
    between(&left, &right)
}

impl Planner {
    pub(super) fn move_card(self, entries: &[Acara], payload: String) {
        let Ok(target) = serde_json::from_str::<DropTarget>(&payload) else {
            return;
        };
        let Some(item) = entries
            .iter()
            .find(|e| e.owner && e.drag_key() == target.key)
        else {
            return;
        };
        let day = local(item.waktu, self.zone).date();
        let days = (target.date - day).num_days() as i32;
        let order = if days == 0 {
            let Some(over) = target.over.filter(|id| *id != target.key) else {
                return;
            };
            let same_day = entries
                .iter()
                .filter(|e| local(e.waktu, self.zone).date() == day)
                .collect::<Vec<_>>();
            let Some(order) = new_order(&same_day, item, &over) else {
                self.ui
                    .error("Urutan berubah. Muat ulang kalender sebelum mencoba lagi.");
                return;
            };
            order
        } else {
            Vec::new()
        };
        let ui = self.ui;
        if ui.busy.get_untracked() {
            return;
        }
        let action = Edit::MoveAgenda {
            item: item.source,
            from: item.waktu,
            days,
            order,
        };
        let class = item.kelas;
        let mode = self.mode.get_untracked();
        let focus = self.focus.get_untracked();
        // A keyboard step can leave the week or month on screen. Keep the
        // destination visible after a successful move so focus follows it.
        let visible = match TAMPILAN[mode].0 {
            Tampilan::Minggu => minggu_dari(focus).contains(&target.date),
            Tampilan::Bulan => kisi_bulan(focus).contains(&target.date),
            Tampilan::Agenda => target.date.with_day(1) == focus.with_day(1),
        };
        ui.busy.set(true);
        leptos::task::spawn_local(async move {
            let result = crate::api::edit(class, action).await;
            if result.is_ok() && !self.focus.is_disposed() {
                let next = if visible { focus } else { target.date };
                ui.calendar.set(Some((next, mode)));
            }
            ui.finish(result, None, None).await;
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorting_does_not_touch_a_neighbours_owner_or_time() {
        let make = |i| Acara {
            kelas: i,
            waktu: 1_800_000_000,
            source: AgendaItem::Task(1),
            ..Default::default()
        };
        let a = make(1);
        let b = make(2);
        let c = make(3);
        let day = [&a, &b, &c];
        let first = new_order(&day, &c, &a.drag_key()).unwrap();
        let middle = new_order(&day, &a, &b.drag_key()).unwrap();
        let last = new_order(&day, &a, &c.drag_key()).unwrap();
        assert!(first < a.position());
        assert!(b.position() < middle && middle < c.position());
        assert!(last > c.position());
        let mut low = vec![4, 255, 255];
        let high = vec![5, 0, 0, 128];
        for _ in 0..100 {
            let key = between(&low, &high).unwrap();
            assert!(low < key && key < high);
            low = key;
        }
    }
}
