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
