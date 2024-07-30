use super::AgentId;
use std::collections::{HashMap, HashSet, VecDeque};

#[must_use]
pub struct Agent {
    pub id: AgentId,
    pub matches: HashSet<AgentId>,
    pub preferences: Vec<AgentId>,
    offers_left: VecDeque<AgentId>,
    rankings: HashMap<AgentId, usize>,
    capacity: usize,
}

// Creation methods
impl Agent {
    pub fn new(id: &str, preferences: &[&str]) -> Self {
        // convert preferences into a list of AgentIds
        let mut prefs = Vec::new();
        let mut rankings = HashMap::new();
        let mut offers_left = VecDeque::new();
        for (i, pref) in preferences.iter().enumerate() {
            let pref = *pref;
            prefs.push(AgentId::from(pref));
            rankings.insert(AgentId::from(pref), i + 1);
            offers_left.push_back(AgentId::from(pref));
        }
        // instantiate the agent and return it
        Agent {
            id: AgentId::from(id),
            matches: HashSet::new(),
            preferences: prefs,
            offers_left,
            rankings,
            capacity: 1,
        }
    }

    pub fn with_capacity(mut self, capacity: usize) -> Self {
        self.capacity = capacity;
        self
    }
}

// ==================================================================
// Implements the Ranks trait for Agent
// ==================================================================

impl Agent {
    #[must_use]
    pub fn ranks(&self, proposal: &AgentId) -> bool {
        self.rank_for(proposal).is_some()
    }

    /// Return the agent's ranked value of a given proposal
    fn rank_for(&self, proposal: &AgentId) -> Option<&usize> {
        self.rankings.get(proposal)
    }

    fn max_rank(&self) -> Option<usize> {
        self.matches
            .iter()
            .filter_map(|m| self.rank_for(m))
            .max_by(|a, b| a.cmp(b))
            .cloned()
    }

    pub fn preferred_offers(&self) -> Vec<&AgentId> {
        if let Some(max_rank) = self.max_rank() {
            self.preferences
                .iter()
                .filter(|&pref| {
                    // Check if the preference is not in the matches and has a lower rank than max_rank
                    !self.matches.contains(pref)
                        && self.rank_for(pref).map_or(false, |&rank| rank < max_rank)
                })
                .collect()
        } else {
            // If there is no max rank, return all preferences that are not in matches
            self.preferences
                .iter()
                .filter(|&pref| !self.matches.contains(pref))
                .collect()
        }
    }

    /// Check if the agent prefers the new offer to an existing offer
    pub fn prefers_new_offer(&self, current: &AgentId, new: &AgentId) -> Result<bool, &str> {
        // Return an error if current offer wasn't ranked
        let current_rank = self
            .rank_for(current)
            .ok_or("Current offer wasn't ranked")?;
        // Otherwise compare the two rankings
        let new_rank = self.rank_for(new);
        Ok(match new_rank {
            None => true,
            // new offer is preferred if its rank is *lower* than the current offer
            Some(new_rank) => new_rank < current_rank,
        })
    }
}

// ==================================================================
// Implements the Matchable trait for Agent
// ==================================================================

pub trait Matchable<T> {
    /// Check if the implementer has capacity for additional matches
    fn has_capacity(&self) -> bool;

    /// Check if the number of matches exceeds the implementer's capacity
    fn is_over_capacity(&self) -> bool;

    // Check if the imp
    fn has_offers_left(&self) -> bool;

    fn next_offer(&mut self) -> Option<T>;

    fn pair(&mut self, other: &T);

    fn unpair(&mut self, other: &T);

    fn reject_extra_offers(&mut self) -> Vec<T>;
}

impl Matchable<AgentId> for Agent {
    /// Check if an agent has capacity for additional matches
    fn has_capacity(&self) -> bool {
        self.capacity > self.matches.len()
    }

    /// Check if the number of matches for an agent exceeds their capacity
    fn is_over_capacity(&self) -> bool {
        self.capacity < self.matches.len()
    }

    /// Check if an agent still has offers left to make
    fn has_offers_left(&self) -> bool {
        !self.offers_left.is_empty()
    }

    /// Get the next offer the agent wants to make
    fn next_offer(&mut self) -> Option<AgentId> {
        self.offers_left.pop_front()
    }

    fn pair(&mut self, other: &AgentId) {
        self.matches.insert(other.clone());
    }

    fn unpair(&mut self, other: &AgentId) {
        self.matches.remove(other);
    }

    fn reject_extra_offers(&mut self) -> Vec<AgentId> {
        let mut rejected = Vec::new();
        let excess_offers = self.matches.len() - self.capacity;
        for _ in 0..excess_offers {
            let to_remove = self.matches.iter().next().unwrap().clone();
            self.matches.take(&to_remove);
            rejected.push(to_remove);
        }
        rejected
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "Alice";
    const PREFS: [&str; 4] = ["Bob", "Carol", "David", "Eve"];
    const TOP_CHOICE: &str = "Bob";
    const LAST_CHOICE: &str = "Eve";
    const FAKE_CHOICE: &str = "Zane";

    fn mock_agent() -> Agent {
        Agent::new(ID, &PREFS)
    }

    // ==================================================================
    // Tests the creation methods
    // ==================================================================

    mod creation_tests {
        use super::*;

        #[test]
        fn create_new_agent_with_defaults() {
            // act
            let got = mock_agent();
            // assert
            assert_eq!(got.id, AgentId::from(ID));
            assert_eq!(got.capacity, 1);
            assert_eq!(got.preferences.len(), PREFS.len());
        }

        #[test]
        fn create_new_agent_with_capacity() {
            // arrange
            let capacity = 3;
            // act
            let got = Agent::new(ID, &PREFS).with_capacity(capacity);
            // assert
            assert_eq!(got.capacity, capacity);
        }
    }

    // ==================================================================
    // Tests the ranks methods
    // ==================================================================

    mod ranking_tests {

        use super::*;

        #[test]
        fn ranks_top_choice_is_true() {
            // arrange
            let agent = mock_agent();
            let wanted = true;
            // act
            let got = agent.ranks(&AgentId::from(TOP_CHOICE));
            // assert
            assert_eq!(got, wanted, "Got: {got:?}, but wanted: {wanted:?}");
        }

        #[test]
        fn ranks_fake_choice_is_false() {
            // arrange
            let agent = mock_agent();
            let wanted = false;
            // act
            let got = agent.ranks(&AgentId::from(FAKE_CHOICE));
            // assert
            assert_eq!(got, wanted, "Got: {got:?}, but wanted: {wanted:?}");
        }

        #[test]
        fn rank_for_top_choice_is_1() {
            // arrange
            let agent = mock_agent();
            let wanted = Some(&1);
            // act
            let got = agent.rank_for(&AgentId::from(TOP_CHOICE));
            // assert
            assert_eq!(got, wanted, "Got: {got:?}, but wanted: {wanted:?}");
        }

        #[test]
        fn rank_for_last_choice_is_4() {
            // arrange
            let agent = mock_agent();
            let wanted = Some(&4);
            // act
            let got = agent.rank_for(&AgentId::from(LAST_CHOICE));
            // assert
            assert_eq!(got, wanted, "Got: {got:?}, but wanted: {wanted:?}");
        }

        #[test]
        fn rank_for_fake_choice_is_none() {
            // arrange
            let agent = mock_agent();
            let wanted: Option<&usize> = None;
            // act
            let got = agent.rank_for(&AgentId::from("Frank"));
            // assert
            assert_eq!(got, wanted, "Got: {got:?}, but wanted: {wanted:?}");
        }
    }

    #[test]
    fn does_not_prefer_new_offer_if_its_their_last_choice() {
        // arrange
        let agent = mock_agent();
        let wanted: Result<bool, &str> = Ok(false);
        // act
        let got: Result<bool, &str> =
            agent.prefers_new_offer(&AgentId::from(TOP_CHOICE), &AgentId::from(LAST_CHOICE));
        // assert
        assert_eq!(got, wanted, "Got: {got:?}, but wanted: {wanted:?}");
    }

    #[test]
    fn prefers_new_offer_if_its_their_top_choice() {
        // arrange
        let agent = mock_agent();
        let wanted: Result<bool, &str> = Ok(true);
        // act
        let got: Result<bool, &str> =
            agent.prefers_new_offer(&AgentId::from(LAST_CHOICE), &AgentId::from(TOP_CHOICE));
        // assert
        assert_eq!(got, wanted, "Got: {got:?}, but wanted: {wanted:?}");
    }

    #[test]
    fn agent_reject_extra_offers() {
        // arrange - add enough matches to exceed capacity
        let mut agent = mock_agent();
        agent.capacity = 1;
        agent.matches.insert(AgentId::from(TOP_CHOICE));
        agent.matches.insert(AgentId::from(LAST_CHOICE));
        // act
        let rejected = agent.reject_extra_offers();
        // assert
        assert_eq!(rejected.len(), 1);
        assert_eq!(agent.matches.len(), 1);
    }

    // ==================================================================
    // Tests the Matchable implementation
    // ==================================================================

    mod matchable_tests {

        use super::*;

        #[test]
        fn agent_has_capacity() {
            // arrange
            let mut agent = mock_agent();
            // assert
            assert!(agent.has_capacity());
            agent.matches.insert(AgentId::from(TOP_CHOICE));
            assert!(!agent.has_capacity());
        }

        #[test]
        fn agent_is_over_capacity() {
            // arrange
            let mut agent = mock_agent();
            // assert - not over capacity if total matches equals capacity
            agent.capacity = 1;
            agent.matches.insert(AgentId::from(TOP_CHOICE));
            assert!(!agent.is_over_capacity());
            // assert - over capacity if total matches exceeds capacity
            agent.matches.insert(AgentId::from(LAST_CHOICE));
            assert!(agent.is_over_capacity());
        }

        #[test]
        fn agent_has_offers_left() {
            // arrange
            let agent = mock_agent();
            // assert
            assert!(agent.has_offers_left());
        }

        #[test]
        fn agent_has_no_offers_left() {
            // arrange - remove all offers
            let mut agent = mock_agent();
            for _ in 0..agent.offers_left.len() {
                agent.next_offer();
            }
            // assert - does NOT have offers left
            assert!(!agent.has_offers_left());
        }

        #[test]
        fn next_offer_returns_candidates_in_rank_order() {
            // arrange
            let mut agent = mock_agent();
            // assert
            assert_eq!(agent.next_offer(), Some(AgentId::from(TOP_CHOICE)));
            assert_eq!(agent.next_offer(), Some(AgentId::from("Carol")));
            assert_eq!(agent.next_offer(), Some(AgentId::from("David")));
            assert_eq!(agent.next_offer(), Some(AgentId::from(LAST_CHOICE)));
            assert_eq!(agent.next_offer(), None);
        }

        #[test]
        fn pair_adds_id_to_list_of_matches() {
            // arrange
            let mut agent = mock_agent();
            let top_choice = AgentId::from(TOP_CHOICE);
            // act
            agent.pair(&top_choice);
            // assert
            assert!(
                agent.matches.contains(&top_choice), // DOES contain
                "Agent's matches: {:?}",
                agent.matches
            );
        }

        #[test]
        fn unpair_removes_id_from_list_of_matches() {
            // arrange - pair agent with their top choice
            let mut agent = mock_agent();
            let top_choice = AgentId::from(TOP_CHOICE);
            agent.pair(&top_choice);
            assert!(agent.matches.contains(&top_choice));
            // act
            agent.unpair(&top_choice);
            // assert
            assert!(
                !agent.matches.contains(&top_choice), // does NOT contain
                "Agent's matches: {:?}",
                agent.matches
            );
        }
    }
}
