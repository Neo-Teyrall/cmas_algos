use super::{ClusteringBaseOnMinimizationAndQuartilDistance, SimpleDistanceClustering};

pub enum ClusteringMethods{
    SimpleDistance(SimpleDistanceClustering),
    GraphMinimizedDistance(ClusteringBaseOnMinimizationAndQuartilDistance),
}
