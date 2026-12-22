use std::collections::BTreeMap;

pub(crate) trait HeadingMgmt {
    fn add_heading(&mut self, heading: &str) -> &mut Self;
    fn remove_heading(&mut self, heading: &str) -> &mut Self;
    fn contains(&self, heading: &str) -> bool;
}

impl HeadingMgmt for BTreeMap<u8, String> {
    /// Numbers the new heading after the highest key, and keeps Miscellaneous
    /// last when it is. When the keys leave no room below the maximum, the
    /// headings are renumbered from 1 in their order first; a heading that still
    /// does not fit is not added.
    fn add_heading(&mut self, heading: &str) -> &mut Self {
        if self.contains(heading) {
            return self;
        }

        let placement = match self.placement(heading) {
            Some(placement) => Some(placement),
            None if self.len() < usize::from(u8::MAX) => {
                self.renumber();
                self.placement(heading)
            }
            None => None,
        };
        let Some((key, misc_follows)) = placement else {
            log::warn!(
                "no room to number the group `{heading}` below the maximum key ({})",
                u8::MAX
            );
            return self;
        };

        self.insert(key, heading.to_string());
        if misc_follows {
            self.insert(key + 1, "Miscellaneous".to_string());
        }

        self
    }

    fn remove_heading(&mut self, heading: &str) -> &mut Self {
        let bt = self.clone();
        let Some(entry) = bt.iter().find(|e| e.1 == heading) else {
            return self;
        };
        let key = entry.0;
        self.remove(key);

        self
    }

    fn contains(&self, heading: &str) -> bool {
        self.iter().any(|e| e.1 == heading)
    }
}

/// Numbering of the headings of a configuration.
trait Numbering {
    /// The key for a new heading, and whether Miscellaneous moves up to the key
    /// after it; `None` when the keys leave no room below the maximum.
    fn placement(&self, heading: &str) -> Option<(u8, bool)>;

    /// Numbers the headings from 1, in their order.
    fn renumber(&mut self);
}

impl Numbering for BTreeMap<u8, String> {
    fn placement(&self, heading: &str) -> Option<(u8, bool)> {
        let (key, misc_follows) = match self.last_key_value() {
            Some((key, name)) if name == "Miscellaneous" && heading != "Miscellaneous" => {
                (*key, true)
            }
            Some((key, _)) => (key.saturating_add(1), false),
            None => (1, false),
        };
        // Miscellaneous moves up one place, so it needs the key after the new one.
        let highest = if misc_follows {
            key.saturating_add(1)
        } else {
            key
        };
        (highest != u8::MAX).then_some((key, misc_follows))
    }

    fn renumber(&mut self) {
        let names: Vec<String> = std::mem::take(self).into_values().collect();
        for (key, name) in (1..=u8::MAX).zip(names) {
            self.insert(key, name);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::HeadingMgmt;

    #[test]
    fn test_keep_misc_last() {
        let mut headings = BTreeMap::new();
        headings.add_heading("added");
        assert!(headings.first_entry().is_some());
        headings.add_heading("Miscellaneous");
        assert!(headings.last_entry().is_some());
        let last = headings.last_entry().unwrap();
        let last = last.get();
        assert_eq!(last, &"Miscellaneous".to_string());
        headings.add_heading("changed");
        assert!(headings.last_entry().is_some());
        let last = headings.last_entry().unwrap();
        let last = last.get();
        assert_eq!(last, &"Miscellaneous".to_string());
    }

    #[test]
    fn test_adding_group_idempotence() {
        let mut headings = BTreeMap::new();
        headings.add_heading("added");
        assert_eq!(headings.len(), 1);
        assert!(headings.last_entry().is_some());
        headings.add_heading("added");
        assert_eq!(headings.len(), 1);
        assert!(headings.last_entry().is_some());
    }

    fn headings(entries: &[(u8, &str)]) -> BTreeMap<u8, String> {
        entries
            .iter()
            .map(|(key, name)| (*key, (*name).to_string()))
            .collect()
    }

    /// A heading is numbered after the highest key, so it sorts after the
    /// existing ones however the keys were chosen.
    #[test]
    fn a_new_heading_follows_a_high_key() {
        let mut map = headings(&[(10, "Added")]);

        map.add_heading("Fixed");

        assert_eq!(map, headings(&[(10, "Added"), (11, "Fixed")]));
    }

    /// A gap in the keys does not make a new heading replace an existing one.
    #[test]
    fn a_new_heading_does_not_replace_one_after_a_gap() {
        let mut map = headings(&[(1, "Added"), (3, "Fixed")]);

        map.add_heading("Changed");

        assert_eq!(map, headings(&[(1, "Added"), (3, "Fixed"), (4, "Changed")]));
    }

    /// Miscellaneous stays last and keeps the other headings, with a gap too.
    #[test]
    fn miscellaneous_stays_last_after_a_gap() {
        let mut map = headings(&[(1, "Added"), (5, "Miscellaneous")]);

        map.add_heading("Fixed");

        assert_eq!(
            map,
            headings(&[(1, "Added"), (5, "Fixed"), (6, "Miscellaneous")])
        );
    }

    /// When the next key is out of range the headings are renumbered from 1, in
    /// their order, to make room.
    #[test]
    fn a_high_key_is_renumbered_to_make_room() {
        let mut map = headings(&[(100, "Added"), (254, "Fixed")]);

        map.add_heading("Changed");

        assert_eq!(map, headings(&[(1, "Added"), (2, "Fixed"), (3, "Changed")]));
    }

    /// Miscellaneous is still last after the renumbering.
    #[test]
    fn miscellaneous_stays_last_when_the_keys_are_renumbered() {
        let mut map = headings(&[(100, "Added"), (254, "Miscellaneous")]);

        map.add_heading("Fixed");

        assert_eq!(
            map,
            headings(&[(1, "Added"), (2, "Fixed"), (3, "Miscellaneous")])
        );
    }

    /// Miscellaneous is not moved when another heading comes after it.
    #[test]
    fn a_heading_follows_miscellaneous_when_it_is_not_last() {
        let mut map = headings(&[(3, "Miscellaneous"), (5, "Added")]);

        map.add_heading("Fixed");

        assert_eq!(
            map,
            headings(&[(3, "Miscellaneous"), (5, "Added"), (6, "Fixed")])
        );
    }

    /// With every key from 1 to 254 in use there is no room: nothing changes.
    #[test]
    fn a_heading_is_not_added_when_there_is_no_room() {
        let full: Vec<(u8, String)> = (1..=254).map(|key| (key, format!("H{key}"))).collect();
        let mut map: BTreeMap<u8, String> = full.iter().cloned().collect();
        map.add_heading("Fixed");
        assert_eq!(map, full.into_iter().collect::<BTreeMap<_, _>>());

        let mut full: BTreeMap<u8, String> =
            (1..=253).map(|key| (key, format!("H{key}"))).collect();
        full.insert(254, "Miscellaneous".to_string());
        let before = full.clone();
        full.add_heading("Fixed");
        assert_eq!(full, before);
    }
}
