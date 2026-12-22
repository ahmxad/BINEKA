/// What the cat is currently doing.
///
/// # Examples
///
/// ```
/// use bineka::sim::Activity;
///
/// // A cat falls asleep only after sitting down.
/// assert!(Activity::Sit.successors().contains(&Activity::Sleep));
/// assert!(!Activity::Idle.successors().contains(&Activity::Sleep));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Activity {
    /// Standing still.
    Idle,
    /// Sitting down.
    Sit,
    /// Curled up asleep.
    Sleep,
    /// Batting at something with a paw.
    Play,
    /// Having a good stretch.
    Stretch,
}

impl Activity {
    /// Every activity.
    pub const ALL: [Activity; 5] = [
        Activity::Idle,
        Activity::Sit,
        Activity::Sleep,
        Activity::Play,
        Activity::Stretch,
    ];

    /// The activities a cat may switch to after this one.
    ///
    /// The list keeps behaviour natural: a cat never repeats the same
    /// activity, falls asleep only after sitting down, and wakes up into
    /// sitting, standing or a stretch.
    pub const fn successors(self) -> &'static [Activity] {
        match self {
            Activity::Idle => &[Activity::Sit, Activity::Play, Activity::Stretch],
            Activity::Sit => &[Activity::Idle, Activity::Sleep, Activity::Play],
            Activity::Sleep => &[Activity::Sit, Activity::Idle, Activity::Stretch],
            Activity::Play | Activity::Stretch => &[Activity::Idle, Activity::Sit],
        }
    }

    /// A short human readable name.
    pub const fn label(self) -> &'static str {
        match self {
            Activity::Idle => "Idle",
            Activity::Sit => "Sit",
            Activity::Sleep => "Sleep",
            Activity::Play => "Play",
            Activity::Stretch => "Stretch",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_activity_never_follows_itself() {
        for activity in Activity::ALL {
            assert!(!activity.successors().contains(&activity), "{activity:?}");
        }
    }

    #[test]
    fn every_activity_has_somewhere_to_go() {
        for activity in Activity::ALL {
            assert!(!activity.successors().is_empty());
        }
    }

    #[test]
    fn sleep_is_only_reachable_from_sitting() {
        let before_sleep: Vec<Activity> = Activity::ALL
            .into_iter()
            .filter(|a| a.successors().contains(&Activity::Sleep))
            .collect();
        assert_eq!(before_sleep, vec![Activity::Sit]);
    }

    #[test]
    fn every_activity_can_eventually_reach_every_other() {
        for start in Activity::ALL {
            let mut reached = vec![start];
            let mut frontier = vec![start];
            while let Some(current) = frontier.pop() {
                for next in current.successors() {
                    if !reached.contains(next) {
                        reached.push(*next);
                        frontier.push(*next);
                    }
                }
            }
            assert_eq!(reached.len(), Activity::ALL.len(), "from {start:?}");
        }
    }

    #[test]
    fn labels_are_distinct() {
        for (i, a) in Activity::ALL.iter().enumerate() {
            for b in &Activity::ALL[i + 1..] {
                assert_ne!(a.label(), b.label());
            }
        }
    }
}
