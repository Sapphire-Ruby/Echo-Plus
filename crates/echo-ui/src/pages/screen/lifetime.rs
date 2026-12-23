//! 从第一条前台记录到现在。所有日期均按 Echo 的逻辑日切分，实际起止时刻按当地钟表显示。
use echo_core::convert::format_duration;
use echo_core::daytime::{self, DayStart, TimeZone};
use echo_core::model::TimeRange;
use echo_core::model::{AppId, FocusSpan};
use std::collections::HashMap;
use time::Date;

/// 同名同文件的版本在累计模式下显示为一个应用。保留详情页传来的 id，支持从月视图直接切换。
pub fn group_versions(
    spans: &mut [FocusSpan],
    names: &HashMap<AppId, String>,
    exes: &HashMap<AppId, String>,
    detail: Option<AppId>,
) -> usize {
    let mut reps: HashMap<(String, String), AppId> = HashMap::new();
    let mut aliases = HashMap::new();
    let key = |id: AppId| {
        let name = names.get(&id)?.trim().to_lowercase();
        let exe = exes.get(&id)?.trim().to_lowercase();
        (!exe.is_empty() && !name.is_empty()).then_some((name, exe))
    };
    if let Some(id) = detail
        && let Some(k) = key(id)
    {
        reps.insert(k, id);
    }
    for s in spans {
        let id = s.app_id;
        s.app_id = *aliases
            .entry(id)
            .or_insert_with(|| key(id).map(|k| *reps.entry(k).or_insert(id)).unwrap_or(id));
    }
    aliases.values().filter(|&&v| Some(v) == detail).count()
}
use super::charts::{SimpleBar, short_duration};
use super::view::{Stat, clock, percent};

pub fn date(d: Date) -> String {
    format!("{}.{:02}.{:02}", d.year(), u8::from(d.month()), d.day())
}
pub fn timestamp(ts: i64, tz: &dyn TimeZone) -> String {
    let d = daytime::logical_day(ts, DayStart::new(0, 0), tz);
    format!("{} {}", date(d), clock(ts, tz))
}
pub fn since_first_use(daily: &[(Date, i64)]) -> &[(Date, i64)] {
    &daily[daily
        .iter()
        .position(|(_, n)| *n > 0)
        .unwrap_or(daily.len())..]
}
fn month_key(d: Date) -> (i32, u8) {
    (d.year(), u8::from(d.month()))
}

/// 连续日序列已补齐空白日期；零使用的月份仍参与月均。
fn months(daily: &[(Date, i64)]) -> Vec<(Date, i64)> {
    daily
        .chunk_by(|a, b| month_key(a.0) == month_key(b.0))
        .map(|g| (g[0].0, g.iter().map(|r| r.1).sum()))
        .collect()
}
pub fn highlights(days: &[(Date, i64)], total: i64, share: f64) -> [Stat; 4] {
    if days.is_empty() {
        return Default::default();
    }
    let active = days.iter().filter(|r| r.1 > 0).count();
    let months = months(days).len();
    let &(peak, secs) = days.iter().rev().max_by_key(|r| r.1).unwrap();
    [
        Stat {
            label: "累计使用时长".into(),
            value: format_duration(total),
            sub: format!("占全部屏幕时间 {}", percent(share)),
        },
        Stat {
            label: "月均使用".into(),
            value: format_duration(total / months as i64),
            sub: format!("按 {months} 个自然月计算"),
        },
        Stat {
            label: "活跃天数".into(),
            value: format!("{active} 天"),
            sub: format!("活跃日均 {}", format_duration(total / active.max(1) as i64)),
        },
        Stat {
            label: "单日峰值".into(),
            value: format_duration(secs),
            sub: date(peak),
        },
    ]
}

/// 小趋势线和主图采用相同的时间粒度，长历史不让每个应用都生成几千个点。
pub fn compact_series(days: &[(Date, TimeRange)], values: Vec<i64>) -> Vec<i64> {
    if days.len() <= 31 {
        return values;
    }
    let daily: Vec<_> = days.iter().zip(values).map(|((d, _), v)| (*d, v)).collect();
    months(&daily).into_iter().map(|r| r.1).collect()
}

/// 传入自然年内的逐日时长，保留空白月和未来月。
pub fn year_trend(days: &[(Date, i64)], today: Date) -> (String, Vec<SimpleBar>) {
    let values = months(days);
    let peak = values.iter().map(|p| p.1).max().unwrap_or(0).max(1);
    let bars = values
        .into_iter()
        .map(|(d, secs)| {
            let (year, month) = month_key(d);
            let future = month_key(d) > month_key(today);
            SimpleBar {
                label: format!("{month}月"),
                value: if future {
                    0.0
                } else {
                    secs as f32 / peak as f32
                },
                highlight: month_key(d) == month_key(today),
                future,
                tip: format!("{year}年{month}月 · {}", short_duration(secs)),
            }
        })
        .collect();
    ("月度趋势".to_string(), bars)
}

pub fn trend(daily: &[(Date, i64)]) -> (String, Vec<SimpleBar>) {
    let monthly = daily.len() > 31;
    let mut points = if monthly {
        months(daily)
    } else {
        daily.to_vec()
    };
    let yearly = points.len() > 96;
    if yearly {
        points = points
            .chunk_by(|a, b| a.0.year() == b.0.year())
            .map(|g| (g[0].0, g.iter().map(|r| r.1).sum()))
            .collect();
    }
    let title = if yearly {
        "年度趋势"
    } else if monthly {
        "月度趋势"
    } else {
        "每日趋势"
    };
    let max = points.iter().map(|r| r.1).max().unwrap_or(0).max(1);
    let n = points.len();
    let step = n.div_ceil(7).max(1);
    let bars = points
        .iter()
        .enumerate()
        .map(|(k, &(d, secs))| {
            let (y, m) = month_key(d);
            let (long, short) = if yearly {
                (format!("{y}年"), y.to_string())
            } else if monthly {
                (format!("{y}年{m}月"), format!("{y}.{m:02}"))
            } else {
                (date(d), format!("{m}/{}", d.day()))
            };
            let show = k == 0 || k + 1 == n || (k % step == 0 && k + step < n);
            SimpleBar {
                value: secs as f32 / max as f32,
                label: if show { short } else { String::new() },
                tip: format!("{long} · {}", short_duration(secs)),
                highlight: k + 1 == n,
                future: false,
            }
        })
        .collect();
    (title.to_string(), bars)
}

#[derive(Default, Clone, Debug, PartialEq)]
pub struct History {
    pub page: usize,
    pub pages: usize,
    pub count: usize,
    pub rows: Vec<Stat>,
}

const PER_PAGE: usize = 10;
pub fn history(mine: &[echo_core::model::FocusSpan], page: usize, tz: &dyn TimeZone) -> History {
    // 连续写盘或实时尾段可以产生两个相接区间，展示时合并为一条。
    let mut ranges: Vec<(i64, i64)> = Vec::new();
    for s in mine {
        if let Some(last) = ranges.last_mut()
            && last.1 == s.start_ts
        {
            last.1 = s.end_ts;
        } else {
            ranges.push((s.start_ts, s.end_ts));
        }
    }
    let count = ranges.len();
    let pages = count.div_ceil(PER_PAGE);
    let page = page.min(pages.saturating_sub(1));
    let when = |ts: i64| {
        format!(
            "{}:{:02}",
            timestamp(ts, tz),
            daytime::local_secs_of_day(ts, tz) % 60
        )
    };
    let rows = ranges
        .iter()
        .rev()
        .skip(page * PER_PAGE)
        .take(PER_PAGE)
        .map(|&(s, e)| {
            let t = e - s;
            Stat {
                label: when(s),
                value: when(e),
                sub: format!("{:02}:{:02}:{:02}", t / 3600, t / 60 % 60, t % 60),
            }
        })
        .collect();
    History {
        page,
        pages,
        count,
        rows,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use echo_core::daytime::FixedOffset;

    use echo_core::stats::period::day_ranges;
    use time::macros::date;

    #[test]
    fn group_versions_without_mixing_different_programs() {
        let names = HashMap::from([
            (1, "Echo".into()),
            (2, "ECHO".into()),
            (3, "Echo".into()),
            (4, "Editor".into()),
        ]);
        let exes = HashMap::from([
            (1, "echo.exe".into()),
            (2, "Echo.exe".into()),
            (3, "other.exe".into()),
            (4, "echo.exe".into()),
        ]);
        let mut spans: Vec<_> = (1..=4)
            .map(|id| FocusSpan {
                app_id: id,
                start_ts: id * 10,
                end_ts: id * 10 + 5,
            })
            .collect();
        assert_eq!(group_versions(&mut spans, &names, &exes, Some(2)), 2);
        assert_eq!(
            spans.iter().map(|r| r.app_id).collect::<Vec<_>>(),
            [2, 2, 3, 4]
        );
        let totals = super::super::view::usage(&spans);
        assert_eq!((totals[0].app_id, totals[0].secs), (2, 10));
    }

    #[test]
    fn history_paging_and_live_tail() {
        let mut spans: Vec<_> = (0..11)
            .map(|s| FocusSpan {
                app_id: 2,
                start_ts: 60 * s,
                end_ts: 60 * s + 15,
            })
            .collect();
        spans.push(FocusSpan {
            app_id: 2,
            start_ts: 615,
            end_ts: 638,
        });
        let h = history(&spans, 0, &FixedOffset(0));
        assert_eq!((h.count, h.pages, h.rows.len()), (11, 2, 10));
        assert_eq!(h.rows[0].sub, "00:00:38");
        let h = history(&spans, 9, &FixedOffset(0));
        assert_eq!((h.page, h.rows.len()), (1, 1));
        assert_eq!(h.rows[0].label, "1970.01.01 0:00:00");
    }

    #[test]
    fn annual_bars_include_leap_day_and_empty_months() {
        let days: Vec<_> = daytime::days_between(date!(2024 - 01 - 01), date!(2024 - 12 - 31))
            .into_iter()
            .map(|d| (d, if d == date!(2024 - 02 - 29) { 7200 } else { 0 }))
            .collect();
        let (_, bars) = year_trend(&days, date!(2024 - 03 - 01));
        assert_eq!(bars.len(), 12);
        assert_eq!(bars[1].value, 1.0);
        assert!(bars[1].tip.contains("2 小时"));
        assert!(bars[2].highlight);
        assert!(bars[3].future && bars[11].future);
    }
    #[test]
    fn gaps_and_year_changes() {
        let mut all: Vec<_> = daytime::days_between(date!(2025 - 11 - 01), date!(2026 - 02 - 04))
            .into_iter()
            .map(|d| (d, 0))
            .collect();
        all[60].1 = 3600;
        all.last_mut().unwrap().1 = 7200;
        let d = since_first_use(&all);
        let h = highlights(d, 10800, 0.5);
        assert_eq!(h[0].value, "3 小时");
        assert_eq!(h[1].value, "1 小时");
        assert_eq!(h[2].value, "2 天");
        assert_eq!(h[3].sub, "2026.02.04");
        let (title, bars) = trend(d);
        assert_eq!(title, "月度趋势");
        assert_eq!(bars.len(), 3);
        assert_eq!(bars[1].value, 0.);
        assert_eq!(bars[0].label, "2025.12");
        assert_eq!(bars[2].label, "2026.02");
    }

    #[test]
    fn split_at_custom_day_boundary_and_ignore_other_apps() {
        let tz = FixedOffset(8 * 3600);
        let days = day_ranges(
            date!(2026 - 01 - 31),
            date!(2026 - 02 - 01),
            DayStart::default(),
            &tz,
        );
        let cut = days[1].1.start;
        let spans = [
            FocusSpan {
                app_id: 2,
                start_ts: cut - 300,
                end_ts: cut + 600,
            },
            FocusSpan {
                app_id: 3,
                start_ts: cut + 600,
                end_ts: cut + 900,
            },
        ];
        let daily = super::super::detail::per_day(&spans, 2, &days);
        assert_eq!(
            daily,
            [(date!(2026 - 01 - 31), 300), (date!(2026 - 02 - 01), 600)]
        );
        assert_eq!(timestamp(cut - 300, &tz), "2026.02.01 3:55");
        assert_eq!(months(&daily).len(), 2);
        assert_eq!(trend(&daily).1.len(), 2);
    }

    #[test]
    fn empty_and_short_histories() {
        assert!(since_first_use(&[(date!(2026 - 08 - 01), 0)]).is_empty());
        assert!(trend(&[]).1.is_empty());
        let days = [(date!(2026 - 12 - 02), 1)];
        assert_eq!(highlights(&days, 1, 1.0)[2].value, "1 天");
        assert_eq!(trend(&days).1[0].value, 1.);
    }
}
