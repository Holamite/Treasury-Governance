#![cfg_attr(not(feature = "std"), no_std, no_main)]

#[ink::contract]
mod treasury_governance {
    use ink::storage::Mapping;
    use ink::prelude::vec::Vec;
    use ink::prelude::vec;

    use ink::prelude::string::String;

    /// Represents the different types of proposals
    #[derive(Debug, Clone, PartialEq, Eq)]
    #[ink::scale_derive(Encode, Decode, TypeInfo)]
    #[cfg_attr(feature = "std", derive(ink::storage::traits::StorageLayout))]
    pub enum ProposalType {
        Treasury,
        Governance,
        Technical,
        Other,
    }

    /// Voting period options
    #[derive(Debug, Clone, PartialEq, Eq)]
    #[ink::scale_derive(Encode, Decode, TypeInfo)]
    #[cfg_attr(feature = "std", derive(ink::storage::traits::StorageLayout))]
    pub enum VotingPeriod {
        ThreeDays,
        SevenDays,
        FourteenDays,
        ThirtyDays,
    }

    impl VotingPeriod {
        pub fn to_blocks(&self) -> u32 {
            match self {
                VotingPeriod::ThreeDays => 3 * 24 * 60 * 10, // 3 days in blocks (assuming 6s block time)
                VotingPeriod::SevenDays => 7 * 24 * 60 * 10,
                VotingPeriod::FourteenDays => 14 * 24 * 60 * 10,
                VotingPeriod::ThirtyDays => 30 * 24 * 60 * 10,
            }
        }
    }

    /// Quorum threshold options
    #[derive(Debug, Clone, PartialEq, Eq)]
    #[ink::scale_derive(Encode, Decode, TypeInfo)]
    #[cfg_attr(feature = "std", derive(ink::storage::traits::StorageLayout))]
    pub enum QuorumThreshold {
        Five,
        Ten,
        Twenty,
        TwentyFive,
    }

    impl QuorumThreshold {
        pub fn to_percentage(&self) -> u8 {
            match self {
                QuorumThreshold::Five => 5,
                QuorumThreshold::Ten => 10,
                QuorumThreshold::Twenty => 20,
                QuorumThreshold::TwentyFive => 25,
            }
        }
    }

    /// Execution delay options
    #[derive(Debug, Clone, PartialEq, Eq)]
    #[ink::scale_derive(Encode, Decode, TypeInfo)]
    #[cfg_attr(feature = "std", derive(ink::storage::traits::StorageLayout))]
    pub enum ExecutionDelay {
        Immediately,
        OneDay,
        TwoDays,
        SevenDays,
    }

    impl ExecutionDelay {
        pub fn to_blocks(&self) -> u32 {
            match self {
                ExecutionDelay::Immediately => 0,
                ExecutionDelay::OneDay => 24 * 60 * 10,
                ExecutionDelay::TwoDays => 2 * 24 * 60 * 10,
                ExecutionDelay::SevenDays => 7 * 24 * 60 * 10,
            }
        }
    }

    /// Governance parameters for a proposal
    #[derive(Debug, Clone, PartialEq, Eq)]
    #[ink::scale_derive(Encode, Decode, TypeInfo)]
    #[cfg_attr(feature = "std", derive(ink::storage::traits::StorageLayout))]
    pub struct GovernanceParameters {
        pub voting_period: VotingPeriod,
        pub quorum_threshold: QuorumThreshold,
        pub execution_delay: ExecutionDelay,
    }

    /// Voting options for a proposal (now custom strings)
    #[derive(Debug, Clone, PartialEq, Eq)]
    #[ink::scale_derive(Encode, Decode, TypeInfo)]
    #[cfg_attr(feature = "std", derive(ink::storage::traits::StorageLayout))]
    pub struct VotingOptions {
        pub options: Vec<String>,
    }

    /// A vote choice (index into the voting options)
    #[derive(Debug, Clone, PartialEq, Eq)]
    #[ink::scale_derive(Encode, Decode, TypeInfo)]
    #[cfg_attr(feature = "std", derive(ink::storage::traits::StorageLayout))]
    pub struct VoteChoice {
        pub option_index: u32,
        pub option_text: String,
    }

    /// Status of a proposal
    #[derive(Debug, Clone, PartialEq, Eq)]
    #[ink::scale_derive(Encode, Decode, TypeInfo)]
    #[cfg_attr(feature = "std", derive(ink::storage::traits::StorageLayout))]
    pub enum ProposalStatus {
        Active,
        Passed,
        Rejected,
        Executed,
        Expired,
    }

    /// A governance proposal
    #[derive(Debug, Clone, PartialEq, Eq)]
    #[ink::scale_derive(Encode, Decode, TypeInfo)]
    #[cfg_attr(feature = "std", derive(ink::storage::traits::StorageLayout))]
    pub struct Proposal {
        pub id: u32,
        pub title: String,
        pub description: String,
        pub proposal_type: ProposalType,
        pub governance_params: GovernanceParameters,
        pub voting_options: VotingOptions,
        pub proposer: AccountId,
        pub created_at: u32,
        pub voting_end: u32,
        pub execution_time: u32,
        pub status: ProposalStatus,
        pub vote_counts: Vec<u128>,
        pub total_voters: u32,
    }

    /// Vote record for a user on a proposal
    #[derive(Debug, Clone, PartialEq, Eq)]
    #[ink::scale_derive(Encode, Decode, TypeInfo)]
    #[cfg_attr(feature = "std", derive(ink::storage::traits::StorageLayout))]
    pub struct Vote {
        pub voter: AccountId,
        pub choice: VoteChoice,
        pub timestamp: u32,
        pub weight: u128,
    }

    /// Contract storage
    #[ink(storage)]
    pub struct TreasuryGovernance {
        /// Next proposal ID
        next_proposal_id: u32,
        /// All proposals
        proposals: Mapping<u32, Proposal>,
        /// User votes on proposals (proposal_id -> voter -> Vote)
        votes: Mapping<(u32, AccountId), Vote>,
        /// List of all proposal IDs
        proposal_ids: Vec<u32>,
        /// Total number of registered voters (for quorum calculation)
        total_voters: u32,
        /// Contract owner
        owner: AccountId,
    }

    #[ink(event)]
    pub struct ProposalCreated {
        #[ink(topic)]
        proposal_id: u32,
        #[ink(topic)]
        proposer: AccountId,
        title: String,
    }

    #[ink(event)]
    pub struct VoteCast {
        #[ink(topic)]
        proposal_id: u32,
        #[ink(topic)]
        voter: AccountId,
        option_index: u32,
        option_text: String,
        weight: u128,
    }

    #[ink(event)]
    pub struct ProposalExecuted {
        #[ink(topic)]
        proposal_id: u32,
        status: ProposalStatus,
    }

    /// Errors
    #[derive(Debug, PartialEq, Eq)]
    #[ink::scale_derive(Encode, Decode, TypeInfo)]
    pub enum Error {
        ProposalNotFound,
        ProposalNotActive,
        VotingPeriodEnded,
        AlreadyVoted,
        NotAuthorized,
        ProposalNotReadyForExecution,
        InvalidProposal,
    }

    pub type Result<T> = core::result::Result<T, Error>;

    impl TreasuryGovernance {
        #[ink(constructor)]
        pub fn new() -> Self {
            let caller = Self::env().caller();
            Self {
                next_proposal_id: 1,
                proposals: Mapping::new(),
                votes: Mapping::new(),
                proposal_ids: Vec::new(),
                total_voters: 0,
                owner: caller,
            }
        }

        /// Create a new governance proposal
        #[ink(message)]
        pub fn create_proposal(
            &mut self,
            title: String,
            description: String,
            proposal_type: ProposalType,
            governance_params: GovernanceParameters,
            voting_options: Vec<String>
        ) -> Result<u32> {
            let caller = self.env().caller();
            let current_block = self.env().block_number();
            let proposal_id = self.next_proposal_id;

            // Validate voting options
            if voting_options.is_empty() || voting_options.len() > 10 {
                return Err(Error::InvalidProposal);
            }

            let voting_end = current_block
                .checked_add(governance_params.voting_period.to_blocks())
                .expect("voting_end overflow");
            let execution_time = voting_end
                .checked_add(governance_params.execution_delay.to_blocks())
                .expect("execution_time overflow");
            let vote_counts = vec![0u128; voting_options.len()];
            let voting_options_struct = VotingOptions {
                options: voting_options,
            };

            let proposal = Proposal {
                id: proposal_id,
                title: title.clone(),
                description,
                proposal_type,
                governance_params,
                voting_options: voting_options_struct,
                proposer: caller,
                created_at: current_block,
                voting_end,
                execution_time,
                status: ProposalStatus::Active,
                vote_counts,
                total_voters: 0,
            };

            self.proposals.insert(proposal_id, &proposal);
            self.proposal_ids.push(proposal_id);
            self.next_proposal_id = self.next_proposal_id.saturating_add(1);

            self.env().emit_event(ProposalCreated {
                proposal_id,
                proposer: caller,
                title,
            });

            Ok(proposal_id)
        }

        /// Vote on a proposal
        #[ink(message)]
        pub fn vote(&mut self, proposal_id: u32, option_index: u32) -> Result<()> {
            let caller = self.env().caller();
            let current_block = self.env().block_number();

            // Get proposal
            let mut proposal = self.proposals.get(&proposal_id).ok_or(Error::ProposalNotFound)?;

            // Check if proposal is active and voting period hasn't ended
            if proposal.status != ProposalStatus::Active {
                return Err(Error::ProposalNotActive);
            }

            if current_block > proposal.voting_end {
                return Err(Error::VotingPeriodEnded);
            }

            // Validate option index
            if (option_index as usize) >= proposal.voting_options.options.len() {
                return Err(Error::InvalidProposal);
            }

            // Check if user already voted
            if self.votes.get(&(proposal_id, caller)).is_some() {
                return Err(Error::AlreadyVoted);
            }

            // For simplicity, each vote has weight 1
            let weight = 1u128;
            let option_text = proposal.voting_options.options[option_index as usize].clone();

            // Create vote record
            let vote_choice = VoteChoice {
                option_index,
                option_text: option_text.clone(),
            };

            let vote = Vote {
                voter: caller,
                choice: vote_choice,
                timestamp: current_block,
                weight,
            };

            // Update vote counts
            proposal.vote_counts[option_index as usize] = proposal.vote_counts[
                option_index as usize
            ]
                .checked_add(weight)
                .expect("Overflow when adding vote weight");

            proposal.total_voters = proposal.total_voters
                .checked_add(1)
                .expect("Overflow when adding voter");

            // Store vote and update proposal
            self.votes.insert((proposal_id, caller), &vote);
            self.proposals.insert(proposal_id, &proposal);

            self.env().emit_event(VoteCast {
                proposal_id,
                voter: caller,
                option_index,
                option_text,
                weight,
            });

            Ok(())
        }

        /// Get a specific proposal
        #[ink(message)]
        pub fn get_proposal(&self, proposal_id: u32) -> Option<Proposal> {
            self.proposals.get(&proposal_id)
        }

        /// Get all proposal IDs
        #[ink(message)]
        pub fn get_all_proposal_ids(&self) -> Vec<u32> {
            self.proposal_ids.clone()
        }

        /// Get all proposals (limited to avoid gas issues)
        #[ink(message)]
        pub fn get_all_proposals(&self, start_index: u32, limit: u32) -> Vec<Proposal> {
            let mut proposals = Vec::new();
            let start = start_index as usize;
            let end = (
                start_index.checked_add(limit).expect("Overflow in pagination") as usize
            ).min(self.proposal_ids.len());

            for i in start..end {
                if let Some(proposal_id) = self.proposal_ids.get(i) {
                    if let Some(proposal) = self.proposals.get(proposal_id) {
                        proposals.push(proposal);
                    }
                }
            }

            proposals
        }

        /// Get user's vote on a proposal
        #[ink(message)]
        pub fn get_user_vote(&self, proposal_id: u32, user: AccountId) -> Option<Vote> {
            self.votes.get(&(proposal_id, user))
        }

        /// Update proposal status (callable by anyone, checks timing automatically)
        #[ink(message)]
        pub fn update_proposal_status(&mut self, proposal_id: u32) -> Result<()> {
            let mut proposal = self.proposals.get(&proposal_id).ok_or(Error::ProposalNotFound)?;
            let current_block = self.env().block_number();

            if proposal.status != ProposalStatus::Active {
                return Ok(());
            }

            // Check if voting period has ended
            if current_block > proposal.voting_end {
                let total_votes: u128 = proposal.vote_counts.iter().sum();
                let quorum_needed = (self.total_voters as u128)
                    .saturating_mul(
                        proposal.governance_params.quorum_threshold.to_percentage() as u128
                    )
                    .saturating_div(100);

                if total_votes >= quorum_needed {
                    // Find the winning option (highest vote count)
                    let max_votes = proposal.vote_counts.iter().max().unwrap_or(&0);
                    let winning_count = proposal.vote_counts
                        .iter()
                        .filter(|&&x| x == *max_votes)
                        .count();

                    // If there's a clear winner (no tie), mark as passed
                    if winning_count == 1 && *max_votes > 0 {
                        proposal.status = ProposalStatus::Passed;
                    } else {
                        // In case of tie or no votes, mark as rejected
                        proposal.status = ProposalStatus::Rejected;
                    }
                } else {
                    proposal.status = ProposalStatus::Rejected;
                }

                self.proposals.insert(proposal_id, &proposal);

                self.env().emit_event(ProposalExecuted {
                    proposal_id,
                    status: proposal.status.clone(),
                });
            }

            Ok(())
        }

        /// Execute a passed proposal (simplified - just updates status)
        #[ink(message)]
        pub fn execute_proposal(&mut self, proposal_id: u32) -> Result<()> {
            let mut proposal = self.proposals.get(&proposal_id).ok_or(Error::ProposalNotFound)?;
            let current_block = self.env().block_number();

            if proposal.status != ProposalStatus::Passed {
                return Err(Error::ProposalNotReadyForExecution);
            }

            if current_block < proposal.execution_time {
                return Err(Error::ProposalNotReadyForExecution);
            }

            proposal.status = ProposalStatus::Executed;
            self.proposals.insert(proposal_id, &proposal);

            self.env().emit_event(ProposalExecuted {
                proposal_id,
                status: ProposalStatus::Executed,
            });

            Ok(())
        }

        /// Get contract statistics
        #[ink(message)]
        pub fn get_stats(&self) -> (u32, u32, u32) {
            let total_proposals = u32::try_from(self.proposal_ids.len());
            let mut active_proposals = 0u32;
            let mut executed_proposals = 0u32;

            for proposal_id in &self.proposal_ids {
                if let Some(proposal) = self.proposals.get(proposal_id) {
                    match proposal.status {
                        ProposalStatus::Active => {
                            active_proposals = active_proposals
                                .checked_add(1)
                                .expect("active_proposals overflow");
                        }
                        ProposalStatus::Executed => {
                            executed_proposals = executed_proposals
                                .checked_add(1)
                                .expect("executed_proposals overflow");
                        }
                        _ => {}
                    }
                }
            }

            (total_proposals.expect("REASON"), active_proposals, executed_proposals)
        }

        /// Register as a voter (increases total voter count for quorum calculation)
        #[ink(message)]
        pub fn register_voter(&mut self) {
            self.total_voters = self.total_voters
                .checked_add(1)
                .expect("Too many voters registered");
        }

        /// Get total number of registered voters
        #[ink(message)]
        pub fn get_total_voters(&self) -> u32 {
            self.total_voters
        }

        /// Check if a proposal has reached quorum
        #[ink(message)]
        pub fn has_reached_quorum(&self, proposal_id: u32) -> Result<bool> {
            let proposal = self.proposals.get(&proposal_id).ok_or(Error::ProposalNotFound)?;
            let total_votes: u128 = proposal.vote_counts.iter().sum();
            let quorum_needed = (self.total_voters as u128)
                .saturating_mul(proposal.governance_params.quorum_threshold.to_percentage() as u128)
                .checked_div(100)
                .unwrap_or(0);

            Ok(total_votes >= quorum_needed)
        }

        /// Get proposal results
        #[ink(message)]
        pub fn get_proposal_results(&self, proposal_id: u32) -> Result<(Vec<u128>, u32, bool)> {
            let proposal = self.proposals.get(&proposal_id).ok_or(Error::ProposalNotFound)?;
            let has_quorum = self.has_reached_quorum(proposal_id)?;

            Ok((proposal.vote_counts.clone(), proposal.total_voters, has_quorum))
        }

        /// Get voting options for a proposal
        #[ink(message)]
        pub fn get_voting_options(&self, proposal_id: u32) -> Result<Vec<String>> {
            let proposal = self.proposals.get(&proposal_id).ok_or(Error::ProposalNotFound)?;
            Ok(proposal.voting_options.options.clone())
        }

        /// Get detailed voting results with option names
        #[ink(message)]
        pub fn get_detailed_results(&self, proposal_id: u32) -> Result<Vec<(String, u128)>> {
            let proposal = self.proposals.get(&proposal_id).ok_or(Error::ProposalNotFound)?;
            let mut results = Vec::new();

            for (i, option) in proposal.voting_options.options.iter().enumerate() {
                let vote_count = proposal.vote_counts.get(i).unwrap_or(&0);
                results.push((option.clone(), *vote_count));
            }

            Ok(results)
        }

        /// Get winning option (if any)
        #[ink(message)]
        pub fn get_winning_option(&self, proposal_id: u32) -> Result<Option<(String, u128)>> {
            let proposal = self.proposals.get(&proposal_id).ok_or(Error::ProposalNotFound)?;

            if
                let Some((max_index, &max_votes)) = proposal.vote_counts
                    .iter()
                    .enumerate()
                    .max_by_key(|(_, &votes)| votes)
            {
                if max_votes > 0 {
                    let option_name = proposal.voting_options.options[max_index].clone();
                    return Ok(Some((option_name, max_votes)));
                }
            }

            Ok(None)
        }
    }
    // #[cfg(test)]
    // mod tests {
    //     use super::*;

    //     #[ink::test]
    //     fn test_create_proposal() {
    //         let mut contract = TreasuryGovernance::new();

    //         let governance_params = GovernanceParameters {
    //             voting_period: VotingPeriod::Seven,
    //             quorum_threshold: QuorumThreshold::Ten,
    //             execution_delay: ExecutionDelay::OneDay,
    //         };

    //         let voting_options = vec![
    //             "Approve Full Amount".to_string(),
    //             "Approve Half Amount".to_string(),
    //             "Reject".to_string(),
    //             "Request More Info".to_string()
    //         ];

    //         let result = contract.create_proposal(
    //             "Test Proposal".to_string(),
    //             "This is a test proposal".to_string(),
    //             ProposalType::Treasury,
    //             governance_params,
    //             voting_options
    //         );

    //         assert!(result.is_ok());
    //         assert_eq!(result.unwrap(), 1);

    //         let proposal = contract.get_proposal(1).unwrap();
    //         assert_eq!(proposal.title, "Test Proposal");
    //         assert_eq!(proposal.id, 1);
    //         assert_eq!(proposal.voting_options.options.len(), 4);
    //     }

    //     #[ink::test]
    //     fn test_voting() {
    //         let mut contract = TreasuryGovernance::new();
    //         contract.register_voter();

    //         let governance_params = GovernanceParameters {
    //             voting_period: VotingPeriod::SevenDays,
    //             quorum_threshold: QuorumThreshold::Ten,
    //             execution_delay: ExecutionDelay::OneDay,
    //         };

    //         let voting_options = vec!["Yes".to_string(), "No".to_string(), "Abstain".to_string()];

    //         contract
    //             .create_proposal(
    //                 "Test Proposal".to_string(),
    //                 "This is a test proposal".to_string(),
    //                 ProposalType::Treasury,
    //                 governance_params,
    //                 voting_options
    //             )
    //             .unwrap();

    //         let vote_result = contract.vote(1, 0); // Vote for "Yes" (index 0)
    //         assert!(vote_result.is_ok());

    //         let proposal = contract.get_proposal(1).unwrap();
    //         assert_eq!(proposal.vote_counts[0], 1); // First option should have 1 vote
    //         assert_eq!(proposal.total_voters, 1);
    //     }

    //     #[ink::test]
    //     fn test_get_stats() {
    //         let mut contract = TreasuryGovernance::new();

    //         let governance_params = GovernanceParameters {
    //             voting_period: VotingPeriod::SevenDays,
    //             quorum_threshold: QuorumThreshold::Ten,
    //             execution_delay: ExecutionDelay::OneDay,
    //         };

    //         let voting_options = vec!["Option A".to_string(), "Option B".to_string()];

    //         contract
    //             .create_proposal(
    //                 "Test Proposal 1".to_string(),
    //                 "First proposal".to_string(),
    //                 ProposalType::Treasury,
    //                 governance_params.clone(),
    //                 voting_options.clone()
    //             )
    //             .unwrap();

    //         contract
    //             .create_proposal(
    //                 "Test Proposal 2".to_string(),
    //                 "Second proposal".to_string(),
    //                 ProposalType::Governance,
    //                 governance_params,
    //                 voting_options
    //             )
    //             .unwrap();

    //         let (total, active, executed) = contract.get_stats();
    //         assert_eq!(total, 2);
    //         assert_eq!(active, 2);
    //         assert_eq!(executed, 0);
    //     }

    //     #[ink::test]
    //     fn test_custom_voting_options() {
    //         let mut contract = TreasuryGovernance::new();

    //         let governance_params = GovernanceParameters {
    //             voting_period: VotingPeriod::SevenDays,
    //             quorum_threshold: QuorumThreshold::Ten,
    //             execution_delay: ExecutionDelay::OneDay,
    //         };

    //         let voting_options = vec![
    //             "Strongly Agree".to_string(),
    //             "Agree".to_string(),
    //             "Neutral".to_string(),
    //             "Disagree".to_string(),
    //             "Strongly Disagree".to_string()
    //         ];

    //         contract
    //             .create_proposal(
    //                 "Test Custom Options".to_string(),
    //                 "Testing custom voting options".to_string(),
    //                 ProposalType::Treasury,
    //                 governance_params,
    //                 voting_options
    //             )
    //             .unwrap();

    //         let options = contract.get_voting_options(1).unwrap();
    //         assert_eq!(options.len(), 5);
    //         assert_eq!(options[0], "Strongly Agree");
    //         assert_eq!(options[4], "Strongly Disagree");
    //     }
    // }
}
