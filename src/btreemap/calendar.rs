use std::collections::BTreeMap;

/// 日历预订系统
///
/// 支持区间 [start, end) 预订，不允许重叠（O(log n)）。
pub struct MyCalendar {
    // start → end
    bookings: BTreeMap<i32, i32>,
}

impl MyCalendar {
    pub fn new() -> Self {
        MyCalendar {
            bookings: BTreeMap::new(),
        }
    }

    /// 尝试预订 [start, end)。成功返回 true，与已有预订重叠返回 false。
    pub fn book(&mut self, start: i32, end: i32) -> bool {
        // 检查后一个区间：如果 end > 下一个区间的 start，则重叠
        if let Some((&next_start, _)) = self.bookings.range(start..).next() {
            if end > next_start {
                return false;
            }
        }

        // 检查前一个区间：如果 start < 前一个区间的 end，则重叠
        if let Some((_, &prev_end)) = self.bookings.range(..start).next_back() {
            if start < prev_end {
                return false;
            }
        }

        self.bookings.insert(start, end);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calendar_basic() {
        let mut cal = MyCalendar::new();
        assert!(cal.book(10, 20));
        assert!(!cal.book(15, 25)); // 与 [10,20) 重叠
        assert!(cal.book(20, 30));  // 刚好相接，不重叠
    }

    #[test]
    fn test_calendar_multiple() {
        let mut cal = MyCalendar::new();
        assert!(cal.book(10, 20));
        assert!(cal.book(0, 5));
        assert!(cal.book(25, 35));
        assert!(!cal.book(5, 15)); // 与 [10,20) 重叠
    }

    #[test]
    fn test_calendar_wrap() {
        let mut cal = MyCalendar::new();
        assert!(cal.book(5, 10));
        assert!(!cal.book(0, 20)); // 完全覆盖已有区间
    }
}
