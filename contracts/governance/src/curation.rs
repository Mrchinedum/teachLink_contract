pub struct QualityVote {
    pub token_id: u64,
    pub voter: Address,
    pub score: u8,
}
// Sustainability metrics (initial)
pub struct SustainabilityMetrics {
    pub total_calls: u64,
}
