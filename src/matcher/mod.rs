use std::collections::{HashMap, HashSet};

pub mod agent;

pub use agent::{Agent, Matchable};

// ==================================================================
// AgentId struct and implementation
// ==================================================================

#[derive(Hash, Eq, PartialEq, Clone, Debug)]
pub struct AgentId(String);

impl AgentId {
    #[must_use]
    pub fn new(s: String) -> Self {
        AgentId(s)
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<&str> for AgentId {
    fn from(s: &str) -> Self {
        AgentId(s.to_string())
    }
}

// ==================================================================
// Matcher struct and implementation
// ==================================================================

#[must_use]
#[derive(Default)]
pub struct Matcher {
    pub proposers: HashMap<AgentId, Agent>,
    pub recipients: HashMap<AgentId, Agent>,
    round: u32,
    proposers_left: HashSet<AgentId>,
    over_capacity: HashSet<AgentId>,
}

// ==========================
// Matcher creation methods
// ==========================

impl Matcher {
    pub fn new() -> Self {
        Matcher {
            proposers: HashMap::new(),
            recipients: HashMap::new(),
            proposers_left: HashSet::new(),
            over_capacity: HashSet::new(),
            round: 1,
        }
    }

    pub fn add_recipient(&mut self, recipient: Agent) {
        self.recipients.insert(recipient.id.clone(), recipient);
    }

    pub fn with_recipient_list(mut self, recipient_list: Vec<Agent>) -> Self {
        for recipient in recipient_list {
            self.add_recipient(recipient);
        }
        self
    }

    pub fn add_proposer(&mut self, proposer: Agent) {
        self.proposers.insert(proposer.id.clone(), proposer);
    }

    pub fn with_proposer_list(mut self, proposer_list: Vec<Agent>) -> Self {
        for proposer in proposer_list {
            self.add_proposer(proposer);
        }
        self
    }
}

// ==========================
// Matcher matching methods
// ==========================

impl Matcher {
    fn pair(recipient: &mut Agent, proposer: &mut Agent) {
        proposer.pair(&recipient.id);
        recipient.pair(&proposer.id);
    }

    fn unpair(recipient: &mut Agent, proposer: &mut Agent) {
        proposer.unpair(&recipient.id);
        recipient.unpair(&proposer.id);
    }

    /// Removes a proposer from the matching pool if they are out of capacity or offers
    fn check_proposer_capacity(&mut self, proposer_id: &AgentId) {
        if let Some(proposer) = self.proposers.get(proposer_id) {
            if !proposer.has_capacity() || !proposer.has_offers_left() {
                self.proposers_left.remove(proposer_id);
            }
        }
    }

    /// Adds a recipient to the over capacity list if they have too many matches
    fn check_recipient_capacity(&mut self, id: &AgentId) {
        if let Some(recipient) = self.recipients.get(id) {
            if recipient.is_over_capacity() && !self.over_capacity.contains(id) {
                self.over_capacity.insert(id.clone());
            }
        }
    }

    /// Try to get the next preferred recipient who has also ranked the proposer
    pub fn make_next_offer_for(&mut self, proposer_id: &AgentId) -> Option<AgentId> {
        let proposer = self.proposers.get_mut(proposer_id)?;

        while proposer.has_offers_left() {
            // get the proposer's next offer and the recipient of that offer
            let offer = proposer.next_offer()?;
            let recipient = self.recipients.get_mut(&offer)?;

            // if the recipient has ranked the proposer, tentatively pair them
            // then check their capacity for additional matches
            if recipient.ranks(proposer_id) {
                Matcher::pair(recipient, proposer);
                self.check_recipient_capacity(&offer);
                self.check_proposer_capacity(proposer_id);
                return Some(offer);
            }
        }
        // if the proposer has no offers left to make,
        // remove them from the pool and return None
        self.proposers_left.remove(proposer_id);
        None
    }

    pub fn reject_offers_for(&mut self, recipient_id: &AgentId) -> Option<Vec<AgentId>> {
        // reject the least preferred offers to get back under capacity
        let recipient = self.recipients.get_mut(recipient_id)?;
        let rejected = recipient.reject_extra_offers();

        // unpair this recipient from each of the rejected proposals
        for offer in &rejected {
            let proposer = self.proposers.get_mut(offer)?;
            Matcher::unpair(recipient, proposer);
            // and if the proposer has more capacity and offers to make,
            // return them to the matching pool
            if proposer.has_capacity() && proposer.has_offers_left() {
                self.proposers_left.insert(offer.clone());
            }
        }

        // return the list of rejected proposals
        Some(rejected)
    }
}

impl Matcher {
    /// Try to match each proposer to their next preferred recipient
    pub fn make_offers(&mut self) {
        // copy the list of remaining proposers, so we can remove them from
        // the list if they are out of capacity or offers to make
        let proposers: Vec<_> = self.proposers_left.iter().cloned().collect();
        // let each proposer make their next valid offer
        for proposer in proposers {
            self.make_next_offer_for(&proposer);
        }
    }

    /// Prune extra offers for recipients that are over their match capacity
    pub fn prune_extra_offers(&mut self) {
        // copy the list of over capacity recipients, so we can remove them
        // from the list as we prune their extra offers
        let recipients: Vec<_> = self.over_capacity.iter().cloned().collect();
        // let each recipient reject their least preferred offers
        for recipient in recipients {
            self.reject_offers_for(&recipient);
            self.over_capacity.remove(&recipient);
        }
    }

    pub fn assign_matches(&mut self) {
        while !self.proposers_left.is_empty() {
            self.round += 1;
            self.make_offers();
            self.prune_extra_offers();
        }
    }
}

// ==================================================================
// Match struct and implementation
// ==================================================================

#[derive(Clone, PartialEq, Debug)]
pub struct Match {
    pub proposer: AgentId,
    pub recipient: AgentId,
}

impl Match {
    pub fn new(proposer: &str, recipient: &str) -> Self {
        Match {
            proposer: AgentId::from(proposer),
            recipient: AgentId::from(recipient),
        }
    }
}

// ==================================================================
// MatchResult struct and implementation
// ==================================================================
pub struct MatchResult {
    proposers: HashMap<AgentId, Agent>,
    recipients: HashMap<AgentId, Agent>,
    matches: Vec<Match>,
    proposers_left: Vec<AgentId>,
    recipients_left: Vec<AgentId>,
}

impl MatchResult {
    /// Get the list list of matches between proposers and recipients
    pub fn matches(&self) -> Vec<Match> {
        self.matches.iter().cloned().collect()
    }

    /// Get the list of proposers who don't have the minimum number of matches
    pub fn proposers_left(&self) -> Vec<AgentId> {
        self.proposers_left.iter().cloned().collect()
    }

    /// Get the list of recipients who don't have the minimum number of matches
    pub fn recipients_left(&self) -> Vec<AgentId> {
        self.recipients_left.iter().cloned().collect()
    }

    /// Get a reference to a proposer by their AgentId
    pub fn get_proposer(&self, proposer_id: &AgentId) -> Option<&Agent> {
        self.proposers.get(proposer_id)
    }

    // Get a reference to a recipient by their AgentId
    pub fn get_recipient(&self, recipient_id: &AgentId) -> Option<&Agent> {
        self.recipients.get(recipient_id)
    }

    fn ranked_current_matches<'a, T>(
        agents: T,
        errors: &mut HashSet<String>,
    ) -> &mut HashSet<String>
    where
        T: Iterator<Item = &'a Agent>,
    {
        for agent in agents {
            // check that the recipient ranked all of their current matches
            // if they didn't, return an error
            for proposal in &agent.matches {
                if !agent.ranks(proposal) {
                    errors.insert(format!(
                        "{} didn't rank {}",
                        agent.id.as_str(),
                        proposal.as_str()
                    ));
                }
            }
        }
        errors
    }

    fn has_capacity_to_match<'a>(
        proposer: &Agent,
        recipient: &Agent,
        errors: &'a mut HashSet<String>,
    ) -> &'a mut HashSet<String> {
        // If recipient doesn't have capacity, return existing errors
        if !recipient.has_capacity() {
            return errors;
        }
        // If proposer has capacity and they ranked the recipient
        // log an error indicating they should be matched
        if proposer.ranks(&recipient.id) && proposer.has_capacity() {
            errors.insert(format!(
                "{} and {} should be matched",
                proposer.id.as_str(),
                recipient.id.as_str(),
            ));
        }
        // Otherwise return existing errors
        errors
    }

    fn prefers_to_current_match<'a>(
        proposer: &Agent,
        recipient: &Agent,
        errors: &'a mut HashSet<String>,
    ) -> &'a mut HashSet<String> {
        for curr_match in &proposer.matches {
            // If the proposer prefers the unmatched recipient to a current match,
            // log an error indicating they should should be matched
            if proposer
                .prefers_new_offer(curr_match, &recipient.id)
                .unwrap_or(false)
            {
                errors.insert(format!(
                    "{} and {} prefer each other to current matches",
                    proposer.id.as_str(),
                    recipient.id.as_str(),
                ));
            }
        }
        errors
    }

    pub fn validate(&self) -> Result<(), HashSet<String>> {
        // Check that proposers and recipients ranked all of their current matches
        let mut errors: HashSet<String> = HashSet::new();
        MatchResult::ranked_current_matches(self.recipients.values(), &mut errors);
        MatchResult::ranked_current_matches(self.proposers.values(), &mut errors);
        // Check if any of the recipient's preferred offers have capacity for more matches
        // or if the proposer and recipient prefer each other to their current matches
        for recipient in self.recipients.values() {
            for proposer in recipient
                .preferred_offers()
                .iter()
                .filter_map(|pref| self.proposers.get(pref))
            {
                MatchResult::has_capacity_to_match(proposer, recipient, &mut errors);
                MatchResult::prefers_to_current_match(proposer, recipient, &mut errors);
            }
        }
        if errors.is_empty() {
            return Ok(());
        }
        Err(errors)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALICE: &str = "Alice";
    const BOB: &str = "Bob";
    const DAN: &str = "Dan";
    const EVE: &str = "Eve";

    fn create_match_result(
        proposers: HashMap<&str, Vec<&str>>,
        recipients: HashMap<&str, Vec<&str>>,
        matches: &[Match],
    ) -> MatchResult {
        let mut p_map: HashMap<AgentId, Agent> = HashMap::new();
        let mut r_map: HashMap<AgentId, Agent> = HashMap::new();
        for (id, prefs) in proposers {
            p_map.insert(AgentId::from(id), Agent::new(id, &prefs));
        }
        for (id, prefs) in recipients {
            r_map.insert(AgentId::from(id), Agent::new(id, &prefs));
        }
        for pair in matches {
            let recipient = r_map.get_mut(&pair.recipient).unwrap();
            let proposer = p_map.get_mut(&pair.proposer).unwrap();
            recipient.pair(&pair.proposer);
            proposer.pair(&pair.recipient);
        }
        MatchResult {
            proposers: p_map,
            recipients: r_map,
            recipients_left: Vec::new(),
            proposers_left: Vec::new(),
            matches: matches.to_vec(),
        }
    }

    mod test_match_result {

        use super::*;

        #[test]
        fn stable_match() {
            // arrange
            let proposers = HashMap::from([(ALICE, vec![BOB])]);
            let recipients = HashMap::from([(BOB, vec![ALICE])]);
            let matches = &[Match {
                proposer: AgentId::from(ALICE),
                recipient: AgentId::from(BOB),
            }];
            let result = create_match_result(proposers, recipients, matches);
            // act
            let got = result.validate();
            // assertion
            assert_eq!(got, Ok(()));
        }

        #[test]
        fn unstable_if_recipient_matched_to_unranked_proposal() {
            // arrange - create agents
            let proposers = HashMap::from([(ALICE, vec![BOB]), (EVE, vec![BOB])]);
            let recipients = HashMap::from([(BOB, vec![ALICE])]);
            let matches = &[Match::new(EVE, BOB)];
            let result = create_match_result(proposers, recipients, matches);
            // act
            let got = result.validate();
            let mut wanted = HashSet::new();
            wanted.insert("Bob didn't rank Eve".to_owned());
            // assertion
            assert_eq!(got, Err(wanted));
        }

        #[test]
        fn unstable_if_unmatched_recipient_and_proposer_prefer_each_other() {
            // arrange - create agents
            let mut proposers = HashMap::new();
            proposers.insert(ALICE, vec![BOB, DAN]);
            proposers.insert(EVE, vec![BOB, DAN]);
            let mut recipients = HashMap::new();
            recipients.insert(BOB, vec![ALICE, EVE]);
            recipients.insert(DAN, vec![EVE, ALICE]);
            let matches = &[Match::new(ALICE, DAN), Match::new(EVE, BOB)];
            let result = create_match_result(proposers, recipients, matches);
            // act
            let got = result.validate();
            // assertion
            let mut wanted = HashSet::new();
            wanted.insert("Alice and Bob prefer each other to current matches".to_owned());
            assert_eq!(got, Err(wanted));
        }

        #[test]
        fn unstable_if_recipient_and_proposer_have_capacity_to_match() {
            // arrange - create agents
            let mut proposers = HashMap::new();
            proposers.insert(ALICE, vec![BOB, DAN]);
            proposers.insert(EVE, vec![BOB, DAN]);
            let mut recipients = HashMap::new();
            recipients.insert(BOB, vec![ALICE, EVE]);
            recipients.insert(DAN, vec![EVE, ALICE]);
            let matches = &[Match::new(ALICE, BOB)];
            let result = create_match_result(proposers, recipients, matches);
            // act
            let got = result.validate();
            // assertion
            let mut wanted = HashSet::new();
            wanted.insert("Eve and Dan should be matched".to_owned());
            assert_eq!(got, Err(wanted));
        }
    }
}
