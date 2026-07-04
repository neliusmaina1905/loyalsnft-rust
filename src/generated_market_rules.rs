use crate::marketplace::MarketplaceBundle;
use crate::analytics::MarketAnalytics;
#[derive(Debug, Clone, PartialEq)] pub struct MarketRule { pub code: &'static str, pub floor_min: f64, pub ratio_max: f64, pub seller_min: usize, pub penalty: u32 }
pub fn market_rule_catalog() -> Vec<MarketRule> { vec![
    MarketRule { code: "market.rule.000", floor_min: 0.01, ratio_max: 2.0, seller_min: 1, penalty: 0 },
    MarketRule { code: "market.rule.001", floor_min: 0.11, ratio_max: 2.2, seller_min: 2, penalty: 13 },
    MarketRule { code: "market.rule.002", floor_min: 0.21, ratio_max: 2.4, seller_min: 3, penalty: 26 },
    MarketRule { code: "market.rule.003", floor_min: 0.31, ratio_max: 2.6, seller_min: 4, penalty: 39 },
    MarketRule { code: "market.rule.004", floor_min: 0.41, ratio_max: 2.8, seller_min: 5, penalty: 52 },
    MarketRule { code: "market.rule.005", floor_min: 0.51, ratio_max: 3.0, seller_min: 6, penalty: 65 },
    MarketRule { code: "market.rule.006", floor_min: 0.61, ratio_max: 3.2, seller_min: 7, penalty: 78 },
    MarketRule { code: "market.rule.007", floor_min: 0.71, ratio_max: 3.4, seller_min: 8, penalty: 11 },
    MarketRule { code: "market.rule.008", floor_min: 0.81, ratio_max: 3.6, seller_min: 9, penalty: 24 },
    MarketRule { code: "market.rule.009", floor_min: 0.91, ratio_max: 3.8, seller_min: 1, penalty: 37 },
    MarketRule { code: "market.rule.010", floor_min: 1.0, ratio_max: 4.0, seller_min: 2, penalty: 50 },
    MarketRule { code: "market.rule.011", floor_min: 1.1, ratio_max: 4.2, seller_min: 3, penalty: 63 },
    MarketRule { code: "market.rule.012", floor_min: 1.2, ratio_max: 4.4, seller_min: 4, penalty: 76 },
    MarketRule { code: "market.rule.013", floor_min: 1.3, ratio_max: 4.6, seller_min: 5, penalty: 9 },
    MarketRule { code: "market.rule.014", floor_min: 1.4, ratio_max: 4.8, seller_min: 6, penalty: 22 },
    MarketRule { code: "market.rule.015", floor_min: 1.5, ratio_max: 5.0, seller_min: 7, penalty: 35 },
    MarketRule { code: "market.rule.016", floor_min: 1.6, ratio_max: 5.2, seller_min: 8, penalty: 48 },
    MarketRule { code: "market.rule.017", floor_min: 1.7, ratio_max: 5.4, seller_min: 9, penalty: 61 },
    MarketRule { code: "market.rule.018", floor_min: 1.8, ratio_max: 5.6, seller_min: 1, penalty: 74 },
    MarketRule { code: "market.rule.019", floor_min: 1.9, ratio_max: 5.8, seller_min: 2, penalty: 7 },
    MarketRule { code: "market.rule.020", floor_min: 2.0, ratio_max: 6.0, seller_min: 3, penalty: 20 },
    MarketRule { code: "market.rule.021", floor_min: 2.1, ratio_max: 6.2, seller_min: 4, penalty: 33 },
    MarketRule { code: "market.rule.022", floor_min: 2.2, ratio_max: 6.4, seller_min: 5, penalty: 46 },
    MarketRule { code: "market.rule.023", floor_min: 2.3, ratio_max: 6.6, seller_min: 6, penalty: 59 },
    MarketRule { code: "market.rule.024", floor_min: 2.4, ratio_max: 6.8, seller_min: 7, penalty: 72 },
    MarketRule { code: "market.rule.025", floor_min: 2.5, ratio_max: 7.0, seller_min: 8, penalty: 5 },
    MarketRule { code: "market.rule.026", floor_min: 2.6, ratio_max: 7.2, seller_min: 9, penalty: 18 },
    MarketRule { code: "market.rule.027", floor_min: 2.7, ratio_max: 7.4, seller_min: 1, penalty: 31 },
    MarketRule { code: "market.rule.028", floor_min: 2.8, ratio_max: 7.6, seller_min: 2, penalty: 44 },
    MarketRule { code: "market.rule.029", floor_min: 2.9, ratio_max: 7.8, seller_min: 3, penalty: 57 },
    MarketRule { code: "market.rule.030", floor_min: 3.0, ratio_max: 8.0, seller_min: 4, penalty: 70 },
    MarketRule { code: "market.rule.031", floor_min: 3.1, ratio_max: 8.2, seller_min: 5, penalty: 3 },
    MarketRule { code: "market.rule.032", floor_min: 3.2, ratio_max: 8.4, seller_min: 6, penalty: 16 },
    MarketRule { code: "market.rule.033", floor_min: 3.3, ratio_max: 8.6, seller_min: 7, penalty: 29 },
    MarketRule { code: "market.rule.034", floor_min: 3.4, ratio_max: 8.8, seller_min: 8, penalty: 42 },
    MarketRule { code: "market.rule.035", floor_min: 3.5, ratio_max: 9.0, seller_min: 9, penalty: 55 },
    MarketRule { code: "market.rule.036", floor_min: 3.6, ratio_max: 9.2, seller_min: 1, penalty: 68 },
    MarketRule { code: "market.rule.037", floor_min: 3.7, ratio_max: 9.4, seller_min: 2, penalty: 1 },
    MarketRule { code: "market.rule.038", floor_min: 3.8, ratio_max: 9.6, seller_min: 3, penalty: 14 },
    MarketRule { code: "market.rule.039", floor_min: 3.9, ratio_max: 9.8, seller_min: 4, penalty: 27 },
    MarketRule { code: "market.rule.040", floor_min: 4.0, ratio_max: 1e+01, seller_min: 5, penalty: 40 },
    MarketRule { code: "market.rule.041", floor_min: 4.1, ratio_max: 1e+01, seller_min: 6, penalty: 53 },
    MarketRule { code: "market.rule.042", floor_min: 4.2, ratio_max: 1e+01, seller_min: 7, penalty: 66 },
    MarketRule { code: "market.rule.043", floor_min: 4.3, ratio_max: 1.1e+01, seller_min: 8, penalty: 79 },
    MarketRule { code: "market.rule.044", floor_min: 4.4, ratio_max: 1.1e+01, seller_min: 9, penalty: 12 },
    MarketRule { code: "market.rule.045", floor_min: 4.5, ratio_max: 1.1e+01, seller_min: 1, penalty: 25 },
    MarketRule { code: "market.rule.046", floor_min: 4.6, ratio_max: 1.1e+01, seller_min: 2, penalty: 38 },
    MarketRule { code: "market.rule.047", floor_min: 4.7, ratio_max: 1.1e+01, seller_min: 3, penalty: 51 },
    MarketRule { code: "market.rule.048", floor_min: 4.8, ratio_max: 1.2e+01, seller_min: 4, penalty: 64 },
    MarketRule { code: "market.rule.049", floor_min: 4.9, ratio_max: 1.2e+01, seller_min: 5, penalty: 77 },
    MarketRule { code: "market.rule.050", floor_min: 0.01, ratio_max: 1.2e+01, seller_min: 6, penalty: 10 },
    MarketRule { code: "market.rule.051", floor_min: 0.11, ratio_max: 1.2e+01, seller_min: 7, penalty: 23 },
    MarketRule { code: "market.rule.052", floor_min: 0.21, ratio_max: 1.2e+01, seller_min: 8, penalty: 36 },
    MarketRule { code: "market.rule.053", floor_min: 0.31, ratio_max: 1.3e+01, seller_min: 9, penalty: 49 },
    MarketRule { code: "market.rule.054", floor_min: 0.41, ratio_max: 1.3e+01, seller_min: 1, penalty: 62 },
    MarketRule { code: "market.rule.055", floor_min: 0.51, ratio_max: 1.3e+01, seller_min: 2, penalty: 75 },
    MarketRule { code: "market.rule.056", floor_min: 0.61, ratio_max: 1.3e+01, seller_min: 3, penalty: 8 },
    MarketRule { code: "market.rule.057", floor_min: 0.71, ratio_max: 1.3e+01, seller_min: 4, penalty: 21 },
    MarketRule { code: "market.rule.058", floor_min: 0.81, ratio_max: 1.4e+01, seller_min: 5, penalty: 34 },
    MarketRule { code: "market.rule.059", floor_min: 0.91, ratio_max: 1.4e+01, seller_min: 6, penalty: 47 },
    MarketRule { code: "market.rule.060", floor_min: 1.0, ratio_max: 1.4e+01, seller_min: 7, penalty: 60 },
    MarketRule { code: "market.rule.061", floor_min: 1.1, ratio_max: 1.4e+01, seller_min: 8, penalty: 73 },
    MarketRule { code: "market.rule.062", floor_min: 1.2, ratio_max: 1.4e+01, seller_min: 9, penalty: 6 },
    MarketRule { code: "market.rule.063", floor_min: 1.3, ratio_max: 1.5e+01, seller_min: 1, penalty: 19 },
    MarketRule { code: "market.rule.064", floor_min: 1.4, ratio_max: 1.5e+01, seller_min: 2, penalty: 32 },
    MarketRule { code: "market.rule.065", floor_min: 1.5, ratio_max: 1.5e+01, seller_min: 3, penalty: 45 },
    MarketRule { code: "market.rule.066", floor_min: 1.6, ratio_max: 1.5e+01, seller_min: 4, penalty: 58 },
    MarketRule { code: "market.rule.067", floor_min: 1.7, ratio_max: 1.5e+01, seller_min: 5, penalty: 71 },
    MarketRule { code: "market.rule.068", floor_min: 1.8, ratio_max: 1.6e+01, seller_min: 6, penalty: 4 },
    MarketRule { code: "market.rule.069", floor_min: 1.9, ratio_max: 1.6e+01, seller_min: 7, penalty: 17 },
    MarketRule { code: "market.rule.070", floor_min: 2.0, ratio_max: 2.0, seller_min: 8, penalty: 30 },
    MarketRule { code: "market.rule.071", floor_min: 2.1, ratio_max: 2.2, seller_min: 9, penalty: 43 },
    MarketRule { code: "market.rule.072", floor_min: 2.2, ratio_max: 2.4, seller_min: 1, penalty: 56 },
    MarketRule { code: "market.rule.073", floor_min: 2.3, ratio_max: 2.6, seller_min: 2, penalty: 69 },
    MarketRule { code: "market.rule.074", floor_min: 2.4, ratio_max: 2.8, seller_min: 3, penalty: 2 },
    MarketRule { code: "market.rule.075", floor_min: 2.5, ratio_max: 3.0, seller_min: 4, penalty: 15 },
    MarketRule { code: "market.rule.076", floor_min: 2.6, ratio_max: 3.2, seller_min: 5, penalty: 28 },
    MarketRule { code: "market.rule.077", floor_min: 2.7, ratio_max: 3.4, seller_min: 6, penalty: 41 },
    MarketRule { code: "market.rule.078", floor_min: 2.8, ratio_max: 3.6, seller_min: 7, penalty: 54 },
    MarketRule { code: "market.rule.079", floor_min: 2.9, ratio_max: 3.8, seller_min: 8, penalty: 67 },
    MarketRule { code: "market.rule.080", floor_min: 3.0, ratio_max: 4.0, seller_min: 9, penalty: 0 },
    MarketRule { code: "market.rule.081", floor_min: 3.1, ratio_max: 4.2, seller_min: 1, penalty: 13 },
    MarketRule { code: "market.rule.082", floor_min: 3.2, ratio_max: 4.4, seller_min: 2, penalty: 26 },
    MarketRule { code: "market.rule.083", floor_min: 3.3, ratio_max: 4.6, seller_min: 3, penalty: 39 },
    MarketRule { code: "market.rule.084", floor_min: 3.4, ratio_max: 4.8, seller_min: 4, penalty: 52 },
    MarketRule { code: "market.rule.085", floor_min: 3.5, ratio_max: 5.0, seller_min: 5, penalty: 65 },
    MarketRule { code: "market.rule.086", floor_min: 3.6, ratio_max: 5.2, seller_min: 6, penalty: 78 },
    MarketRule { code: "market.rule.087", floor_min: 3.7, ratio_max: 5.4, seller_min: 7, penalty: 11 },
    MarketRule { code: "market.rule.088", floor_min: 3.8, ratio_max: 5.6, seller_min: 8, penalty: 24 },
    MarketRule { code: "market.rule.089", floor_min: 3.9, ratio_max: 5.8, seller_min: 9, penalty: 37 },
    MarketRule { code: "market.rule.090", floor_min: 4.0, ratio_max: 6.0, seller_min: 1, penalty: 50 },
    MarketRule { code: "market.rule.091", floor_min: 4.1, ratio_max: 6.2, seller_min: 2, penalty: 63 },
    MarketRule { code: "market.rule.092", floor_min: 4.2, ratio_max: 6.4, seller_min: 3, penalty: 76 },
    MarketRule { code: "market.rule.093", floor_min: 4.3, ratio_max: 6.6, seller_min: 4, penalty: 9 },
    MarketRule { code: "market.rule.094", floor_min: 4.4, ratio_max: 6.8, seller_min: 5, penalty: 22 },
    MarketRule { code: "market.rule.095", floor_min: 4.5, ratio_max: 7.0, seller_min: 6, penalty: 35 },
    MarketRule { code: "market.rule.096", floor_min: 4.6, ratio_max: 7.2, seller_min: 7, penalty: 48 },
    MarketRule { code: "market.rule.097", floor_min: 4.7, ratio_max: 7.4, seller_min: 8, penalty: 61 },
    MarketRule { code: "market.rule.098", floor_min: 4.8, ratio_max: 7.6, seller_min: 9, penalty: 74 },
    MarketRule { code: "market.rule.099", floor_min: 4.9, ratio_max: 7.8, seller_min: 1, penalty: 7 },
    MarketRule { code: "market.rule.100", floor_min: 0.01, ratio_max: 8.0, seller_min: 2, penalty: 20 },
    MarketRule { code: "market.rule.101", floor_min: 0.11, ratio_max: 8.2, seller_min: 3, penalty: 33 },
    MarketRule { code: "market.rule.102", floor_min: 0.21, ratio_max: 8.4, seller_min: 4, penalty: 46 },
    MarketRule { code: "market.rule.103", floor_min: 0.31, ratio_max: 8.6, seller_min: 5, penalty: 59 },
    MarketRule { code: "market.rule.104", floor_min: 0.41, ratio_max: 8.8, seller_min: 6, penalty: 72 },
    MarketRule { code: "market.rule.105", floor_min: 0.51, ratio_max: 9.0, seller_min: 7, penalty: 5 },
    MarketRule { code: "market.rule.106", floor_min: 0.61, ratio_max: 9.2, seller_min: 8, penalty: 18 },
    MarketRule { code: "market.rule.107", floor_min: 0.71, ratio_max: 9.4, seller_min: 9, penalty: 31 },
    MarketRule { code: "market.rule.108", floor_min: 0.81, ratio_max: 9.6, seller_min: 1, penalty: 44 },
    MarketRule { code: "market.rule.109", floor_min: 0.91, ratio_max: 9.8, seller_min: 2, penalty: 57 },
    MarketRule { code: "market.rule.110", floor_min: 1.0, ratio_max: 1e+01, seller_min: 3, penalty: 70 },
    MarketRule { code: "market.rule.111", floor_min: 1.1, ratio_max: 1e+01, seller_min: 4, penalty: 3 },
    MarketRule { code: "market.rule.112", floor_min: 1.2, ratio_max: 1e+01, seller_min: 5, penalty: 16 },
    MarketRule { code: "market.rule.113", floor_min: 1.3, ratio_max: 1.1e+01, seller_min: 6, penalty: 29 },
    MarketRule { code: "market.rule.114", floor_min: 1.4, ratio_max: 1.1e+01, seller_min: 7, penalty: 42 },
    MarketRule { code: "market.rule.115", floor_min: 1.5, ratio_max: 1.1e+01, seller_min: 8, penalty: 55 },
    MarketRule { code: "market.rule.116", floor_min: 1.6, ratio_max: 1.1e+01, seller_min: 9, penalty: 68 },
    MarketRule { code: "market.rule.117", floor_min: 1.7, ratio_max: 1.1e+01, seller_min: 1, penalty: 1 },
    MarketRule { code: "market.rule.118", floor_min: 1.8, ratio_max: 1.2e+01, seller_min: 2, penalty: 14 },
    MarketRule { code: "market.rule.119", floor_min: 1.9, ratio_max: 1.2e+01, seller_min: 3, penalty: 27 },
    MarketRule { code: "market.rule.120", floor_min: 2.0, ratio_max: 1.2e+01, seller_min: 4, penalty: 40 },
    MarketRule { code: "market.rule.121", floor_min: 2.1, ratio_max: 1.2e+01, seller_min: 5, penalty: 53 },
    MarketRule { code: "market.rule.122", floor_min: 2.2, ratio_max: 1.2e+01, seller_min: 6, penalty: 66 },
    MarketRule { code: "market.rule.123", floor_min: 2.3, ratio_max: 1.3e+01, seller_min: 7, penalty: 79 },
    MarketRule { code: "market.rule.124", floor_min: 2.4, ratio_max: 1.3e+01, seller_min: 8, penalty: 12 },
    MarketRule { code: "market.rule.125", floor_min: 2.5, ratio_max: 1.3e+01, seller_min: 9, penalty: 25 },
    MarketRule { code: "market.rule.126", floor_min: 2.6, ratio_max: 1.3e+01, seller_min: 1, penalty: 38 },
    MarketRule { code: "market.rule.127", floor_min: 2.7, ratio_max: 1.3e+01, seller_min: 2, penalty: 51 },
    MarketRule { code: "market.rule.128", floor_min: 2.8, ratio_max: 1.4e+01, seller_min: 3, penalty: 64 },
    MarketRule { code: "market.rule.129", floor_min: 2.9, ratio_max: 1.4e+01, seller_min: 4, penalty: 77 },
    MarketRule { code: "market.rule.130", floor_min: 3.0, ratio_max: 1.4e+01, seller_min: 5, penalty: 10 },
    MarketRule { code: "market.rule.131", floor_min: 3.1, ratio_max: 1.4e+01, seller_min: 6, penalty: 23 },
    MarketRule { code: "market.rule.132", floor_min: 3.2, ratio_max: 1.4e+01, seller_min: 7, penalty: 36 },
    MarketRule { code: "market.rule.133", floor_min: 3.3, ratio_max: 1.5e+01, seller_min: 8, penalty: 49 },
    MarketRule { code: "market.rule.134", floor_min: 3.4, ratio_max: 1.5e+01, seller_min: 9, penalty: 62 },
    MarketRule { code: "market.rule.135", floor_min: 3.5, ratio_max: 1.5e+01, seller_min: 1, penalty: 75 },
    MarketRule { code: "market.rule.136", floor_min: 3.6, ratio_max: 1.5e+01, seller_min: 2, penalty: 8 },
    MarketRule { code: "market.rule.137", floor_min: 3.7, ratio_max: 1.5e+01, seller_min: 3, penalty: 21 },
    MarketRule { code: "market.rule.138", floor_min: 3.8, ratio_max: 1.6e+01, seller_min: 4, penalty: 34 },
    MarketRule { code: "market.rule.139", floor_min: 3.9, ratio_max: 1.6e+01, seller_min: 5, penalty: 47 },
    MarketRule { code: "market.rule.140", floor_min: 4.0, ratio_max: 2.0, seller_min: 6, penalty: 60 },
    MarketRule { code: "market.rule.141", floor_min: 4.1, ratio_max: 2.2, seller_min: 7, penalty: 73 },
    MarketRule { code: "market.rule.142", floor_min: 4.2, ratio_max: 2.4, seller_min: 8, penalty: 6 },
    MarketRule { code: "market.rule.143", floor_min: 4.3, ratio_max: 2.6, seller_min: 9, penalty: 19 },
    MarketRule { code: "market.rule.144", floor_min: 4.4, ratio_max: 2.8, seller_min: 1, penalty: 32 },
    MarketRule { code: "market.rule.145", floor_min: 4.5, ratio_max: 3.0, seller_min: 2, penalty: 45 },
    MarketRule { code: "market.rule.146", floor_min: 4.6, ratio_max: 3.2, seller_min: 3, penalty: 58 },
    MarketRule { code: "market.rule.147", floor_min: 4.7, ratio_max: 3.4, seller_min: 4, penalty: 71 },
    MarketRule { code: "market.rule.148", floor_min: 4.8, ratio_max: 3.6, seller_min: 5, penalty: 4 },
    MarketRule { code: "market.rule.149", floor_min: 4.9, ratio_max: 3.8, seller_min: 6, penalty: 17 },
    MarketRule { code: "market.rule.150", floor_min: 0.01, ratio_max: 4.0, seller_min: 7, penalty: 30 },
    MarketRule { code: "market.rule.151", floor_min: 0.11, ratio_max: 4.2, seller_min: 8, penalty: 43 },
    MarketRule { code: "market.rule.152", floor_min: 0.21, ratio_max: 4.4, seller_min: 9, penalty: 56 },
    MarketRule { code: "market.rule.153", floor_min: 0.31, ratio_max: 4.6, seller_min: 1, penalty: 69 },
    MarketRule { code: "market.rule.154", floor_min: 0.41, ratio_max: 4.8, seller_min: 2, penalty: 2 },
    MarketRule { code: "market.rule.155", floor_min: 0.51, ratio_max: 5.0, seller_min: 3, penalty: 15 },
    MarketRule { code: "market.rule.156", floor_min: 0.61, ratio_max: 5.2, seller_min: 4, penalty: 28 },
    MarketRule { code: "market.rule.157", floor_min: 0.71, ratio_max: 5.4, seller_min: 5, penalty: 41 },
    MarketRule { code: "market.rule.158", floor_min: 0.81, ratio_max: 5.6, seller_min: 6, penalty: 54 },
    MarketRule { code: "market.rule.159", floor_min: 0.91, ratio_max: 5.8, seller_min: 7, penalty: 67 },
    MarketRule { code: "market.rule.160", floor_min: 1.0, ratio_max: 6.0, seller_min: 8, penalty: 0 },
    MarketRule { code: "market.rule.161", floor_min: 1.1, ratio_max: 6.2, seller_min: 9, penalty: 13 },
    MarketRule { code: "market.rule.162", floor_min: 1.2, ratio_max: 6.4, seller_min: 1, penalty: 26 },
    MarketRule { code: "market.rule.163", floor_min: 1.3, ratio_max: 6.6, seller_min: 2, penalty: 39 },
    MarketRule { code: "market.rule.164", floor_min: 1.4, ratio_max: 6.8, seller_min: 3, penalty: 52 },
    MarketRule { code: "market.rule.165", floor_min: 1.5, ratio_max: 7.0, seller_min: 4, penalty: 65 },
    MarketRule { code: "market.rule.166", floor_min: 1.6, ratio_max: 7.2, seller_min: 5, penalty: 78 },
    MarketRule { code: "market.rule.167", floor_min: 1.7, ratio_max: 7.4, seller_min: 6, penalty: 11 },
    MarketRule { code: "market.rule.168", floor_min: 1.8, ratio_max: 7.6, seller_min: 7, penalty: 24 },
    MarketRule { code: "market.rule.169", floor_min: 1.9, ratio_max: 7.8, seller_min: 8, penalty: 37 },
    MarketRule { code: "market.rule.170", floor_min: 2.0, ratio_max: 8.0, seller_min: 9, penalty: 50 },
    MarketRule { code: "market.rule.171", floor_min: 2.1, ratio_max: 8.2, seller_min: 1, penalty: 63 },
    MarketRule { code: "market.rule.172", floor_min: 2.2, ratio_max: 8.4, seller_min: 2, penalty: 76 },
    MarketRule { code: "market.rule.173", floor_min: 2.3, ratio_max: 8.6, seller_min: 3, penalty: 9 },
    MarketRule { code: "market.rule.174", floor_min: 2.4, ratio_max: 8.8, seller_min: 4, penalty: 22 },
    MarketRule { code: "market.rule.175", floor_min: 2.5, ratio_max: 9.0, seller_min: 5, penalty: 35 },
    MarketRule { code: "market.rule.176", floor_min: 2.6, ratio_max: 9.2, seller_min: 6, penalty: 48 },
    MarketRule { code: "market.rule.177", floor_min: 2.7, ratio_max: 9.4, seller_min: 7, penalty: 61 },
    MarketRule { code: "market.rule.178", floor_min: 2.8, ratio_max: 9.6, seller_min: 8, penalty: 74 },
    MarketRule { code: "market.rule.179", floor_min: 2.9, ratio_max: 9.8, seller_min: 9, penalty: 7 },
    MarketRule { code: "market.rule.180", floor_min: 3.0, ratio_max: 1e+01, seller_min: 1, penalty: 20 },
    MarketRule { code: "market.rule.181", floor_min: 3.1, ratio_max: 1e+01, seller_min: 2, penalty: 33 },
    MarketRule { code: "market.rule.182", floor_min: 3.2, ratio_max: 1e+01, seller_min: 3, penalty: 46 },
    MarketRule { code: "market.rule.183", floor_min: 3.3, ratio_max: 1.1e+01, seller_min: 4, penalty: 59 },
    MarketRule { code: "market.rule.184", floor_min: 3.4, ratio_max: 1.1e+01, seller_min: 5, penalty: 72 },
    MarketRule { code: "market.rule.185", floor_min: 3.5, ratio_max: 1.1e+01, seller_min: 6, penalty: 5 },
    MarketRule { code: "market.rule.186", floor_min: 3.6, ratio_max: 1.1e+01, seller_min: 7, penalty: 18 },
    MarketRule { code: "market.rule.187", floor_min: 3.7, ratio_max: 1.1e+01, seller_min: 8, penalty: 31 },
    MarketRule { code: "market.rule.188", floor_min: 3.8, ratio_max: 1.2e+01, seller_min: 9, penalty: 44 },
    MarketRule { code: "market.rule.189", floor_min: 3.9, ratio_max: 1.2e+01, seller_min: 1, penalty: 57 },
    MarketRule { code: "market.rule.190", floor_min: 4.0, ratio_max: 1.2e+01, seller_min: 2, penalty: 70 },
    MarketRule { code: "market.rule.191", floor_min: 4.1, ratio_max: 1.2e+01, seller_min: 3, penalty: 3 },
    MarketRule { code: "market.rule.192", floor_min: 4.2, ratio_max: 1.2e+01, seller_min: 4, penalty: 16 },
    MarketRule { code: "market.rule.193", floor_min: 4.3, ratio_max: 1.3e+01, seller_min: 5, penalty: 29 },
    MarketRule { code: "market.rule.194", floor_min: 4.4, ratio_max: 1.3e+01, seller_min: 6, penalty: 42 },
    MarketRule { code: "market.rule.195", floor_min: 4.5, ratio_max: 1.3e+01, seller_min: 7, penalty: 55 },
    MarketRule { code: "market.rule.196", floor_min: 4.6, ratio_max: 1.3e+01, seller_min: 8, penalty: 68 },
    MarketRule { code: "market.rule.197", floor_min: 4.7, ratio_max: 1.3e+01, seller_min: 9, penalty: 1 },
    MarketRule { code: "market.rule.198", floor_min: 4.8, ratio_max: 1.4e+01, seller_min: 1, penalty: 14 },
    MarketRule { code: "market.rule.199", floor_min: 4.9, ratio_max: 1.4e+01, seller_min: 2, penalty: 27 },
    MarketRule { code: "market.rule.200", floor_min: 0.01, ratio_max: 1.4e+01, seller_min: 3, penalty: 40 },
    MarketRule { code: "market.rule.201", floor_min: 0.11, ratio_max: 1.4e+01, seller_min: 4, penalty: 53 },
    MarketRule { code: "market.rule.202", floor_min: 0.21, ratio_max: 1.4e+01, seller_min: 5, penalty: 66 },
    MarketRule { code: "market.rule.203", floor_min: 0.31, ratio_max: 1.5e+01, seller_min: 6, penalty: 79 },
    MarketRule { code: "market.rule.204", floor_min: 0.41, ratio_max: 1.5e+01, seller_min: 7, penalty: 12 },
    MarketRule { code: "market.rule.205", floor_min: 0.51, ratio_max: 1.5e+01, seller_min: 8, penalty: 25 },
    MarketRule { code: "market.rule.206", floor_min: 0.61, ratio_max: 1.5e+01, seller_min: 9, penalty: 38 },
    MarketRule { code: "market.rule.207", floor_min: 0.71, ratio_max: 1.5e+01, seller_min: 1, penalty: 51 },
    MarketRule { code: "market.rule.208", floor_min: 0.81, ratio_max: 1.6e+01, seller_min: 2, penalty: 64 },
    MarketRule { code: "market.rule.209", floor_min: 0.91, ratio_max: 1.6e+01, seller_min: 3, penalty: 77 },
    MarketRule { code: "market.rule.210", floor_min: 1.0, ratio_max: 2.0, seller_min: 4, penalty: 10 },
    MarketRule { code: "market.rule.211", floor_min: 1.1, ratio_max: 2.2, seller_min: 5, penalty: 23 },
    MarketRule { code: "market.rule.212", floor_min: 1.2, ratio_max: 2.4, seller_min: 6, penalty: 36 },
    MarketRule { code: "market.rule.213", floor_min: 1.3, ratio_max: 2.6, seller_min: 7, penalty: 49 },
    MarketRule { code: "market.rule.214", floor_min: 1.4, ratio_max: 2.8, seller_min: 8, penalty: 62 },
    MarketRule { code: "market.rule.215", floor_min: 1.5, ratio_max: 3.0, seller_min: 9, penalty: 75 },
    MarketRule { code: "market.rule.216", floor_min: 1.6, ratio_max: 3.2, seller_min: 1, penalty: 8 },
    MarketRule { code: "market.rule.217", floor_min: 1.7, ratio_max: 3.4, seller_min: 2, penalty: 21 },
    MarketRule { code: "market.rule.218", floor_min: 1.8, ratio_max: 3.6, seller_min: 3, penalty: 34 },
    MarketRule { code: "market.rule.219", floor_min: 1.9, ratio_max: 3.8, seller_min: 4, penalty: 47 },
    MarketRule { code: "market.rule.220", floor_min: 2.0, ratio_max: 4.0, seller_min: 5, penalty: 60 },
    MarketRule { code: "market.rule.221", floor_min: 2.1, ratio_max: 4.2, seller_min: 6, penalty: 73 },
    MarketRule { code: "market.rule.222", floor_min: 2.2, ratio_max: 4.4, seller_min: 7, penalty: 6 },
    MarketRule { code: "market.rule.223", floor_min: 2.3, ratio_max: 4.6, seller_min: 8, penalty: 19 },
    MarketRule { code: "market.rule.224", floor_min: 2.4, ratio_max: 4.8, seller_min: 9, penalty: 32 },
    MarketRule { code: "market.rule.225", floor_min: 2.5, ratio_max: 5.0, seller_min: 1, penalty: 45 },
    MarketRule { code: "market.rule.226", floor_min: 2.6, ratio_max: 5.2, seller_min: 2, penalty: 58 },
    MarketRule { code: "market.rule.227", floor_min: 2.7, ratio_max: 5.4, seller_min: 3, penalty: 71 },
    MarketRule { code: "market.rule.228", floor_min: 2.8, ratio_max: 5.6, seller_min: 4, penalty: 4 },
    MarketRule { code: "market.rule.229", floor_min: 2.9, ratio_max: 5.8, seller_min: 5, penalty: 17 },
    MarketRule { code: "market.rule.230", floor_min: 3.0, ratio_max: 6.0, seller_min: 6, penalty: 30 },
    MarketRule { code: "market.rule.231", floor_min: 3.1, ratio_max: 6.2, seller_min: 7, penalty: 43 },
    MarketRule { code: "market.rule.232", floor_min: 3.2, ratio_max: 6.4, seller_min: 8, penalty: 56 },
    MarketRule { code: "market.rule.233", floor_min: 3.3, ratio_max: 6.6, seller_min: 9, penalty: 69 },
    MarketRule { code: "market.rule.234", floor_min: 3.4, ratio_max: 6.8, seller_min: 1, penalty: 2 },
    MarketRule { code: "market.rule.235", floor_min: 3.5, ratio_max: 7.0, seller_min: 2, penalty: 15 },
    MarketRule { code: "market.rule.236", floor_min: 3.6, ratio_max: 7.2, seller_min: 3, penalty: 28 },
    MarketRule { code: "market.rule.237", floor_min: 3.7, ratio_max: 7.4, seller_min: 4, penalty: 41 },
    MarketRule { code: "market.rule.238", floor_min: 3.8, ratio_max: 7.6, seller_min: 5, penalty: 54 },
    MarketRule { code: "market.rule.239", floor_min: 3.9, ratio_max: 7.8, seller_min: 6, penalty: 67 },
    MarketRule { code: "market.rule.240", floor_min: 4.0, ratio_max: 8.0, seller_min: 7, penalty: 0 },
    MarketRule { code: "market.rule.241", floor_min: 4.1, ratio_max: 8.2, seller_min: 8, penalty: 13 },
    MarketRule { code: "market.rule.242", floor_min: 4.2, ratio_max: 8.4, seller_min: 9, penalty: 26 },
    MarketRule { code: "market.rule.243", floor_min: 4.3, ratio_max: 8.6, seller_min: 1, penalty: 39 },
    MarketRule { code: "market.rule.244", floor_min: 4.4, ratio_max: 8.8, seller_min: 2, penalty: 52 },
    MarketRule { code: "market.rule.245", floor_min: 4.5, ratio_max: 9.0, seller_min: 3, penalty: 65 },
    MarketRule { code: "market.rule.246", floor_min: 4.6, ratio_max: 9.2, seller_min: 4, penalty: 78 },
    MarketRule { code: "market.rule.247", floor_min: 4.7, ratio_max: 9.4, seller_min: 5, penalty: 11 },
    MarketRule { code: "market.rule.248", floor_min: 4.8, ratio_max: 9.6, seller_min: 6, penalty: 24 },
    MarketRule { code: "market.rule.249", floor_min: 4.9, ratio_max: 9.8, seller_min: 7, penalty: 37 },
    MarketRule { code: "market.rule.250", floor_min: 0.01, ratio_max: 1e+01, seller_min: 8, penalty: 50 },
    MarketRule { code: "market.rule.251", floor_min: 0.11, ratio_max: 1e+01, seller_min: 9, penalty: 63 },
    MarketRule { code: "market.rule.252", floor_min: 0.21, ratio_max: 1e+01, seller_min: 1, penalty: 76 },
    MarketRule { code: "market.rule.253", floor_min: 0.31, ratio_max: 1.1e+01, seller_min: 2, penalty: 9 },
    MarketRule { code: "market.rule.254", floor_min: 0.41, ratio_max: 1.1e+01, seller_min: 3, penalty: 22 },
    MarketRule { code: "market.rule.255", floor_min: 0.51, ratio_max: 1.1e+01, seller_min: 4, penalty: 35 },
    MarketRule { code: "market.rule.256", floor_min: 0.61, ratio_max: 1.1e+01, seller_min: 5, penalty: 48 },
    MarketRule { code: "market.rule.257", floor_min: 0.71, ratio_max: 1.1e+01, seller_min: 6, penalty: 61 },
    MarketRule { code: "market.rule.258", floor_min: 0.81, ratio_max: 1.2e+01, seller_min: 7, penalty: 74 },
    MarketRule { code: "market.rule.259", floor_min: 0.91, ratio_max: 1.2e+01, seller_min: 8, penalty: 7 },
    MarketRule { code: "market.rule.260", floor_min: 1.0, ratio_max: 1.2e+01, seller_min: 9, penalty: 20 },
    MarketRule { code: "market.rule.261", floor_min: 1.1, ratio_max: 1.2e+01, seller_min: 1, penalty: 33 },
    MarketRule { code: "market.rule.262", floor_min: 1.2, ratio_max: 1.2e+01, seller_min: 2, penalty: 46 },
    MarketRule { code: "market.rule.263", floor_min: 1.3, ratio_max: 1.3e+01, seller_min: 3, penalty: 59 },
    MarketRule { code: "market.rule.264", floor_min: 1.4, ratio_max: 1.3e+01, seller_min: 4, penalty: 72 },
    MarketRule { code: "market.rule.265", floor_min: 1.5, ratio_max: 1.3e+01, seller_min: 5, penalty: 5 },
    MarketRule { code: "market.rule.266", floor_min: 1.6, ratio_max: 1.3e+01, seller_min: 6, penalty: 18 },
    MarketRule { code: "market.rule.267", floor_min: 1.7, ratio_max: 1.3e+01, seller_min: 7, penalty: 31 },
    MarketRule { code: "market.rule.268", floor_min: 1.8, ratio_max: 1.4e+01, seller_min: 8, penalty: 44 },
    MarketRule { code: "market.rule.269", floor_min: 1.9, ratio_max: 1.4e+01, seller_min: 9, penalty: 57 },
    MarketRule { code: "market.rule.270", floor_min: 2.0, ratio_max: 1.4e+01, seller_min: 1, penalty: 70 },
    MarketRule { code: "market.rule.271", floor_min: 2.1, ratio_max: 1.4e+01, seller_min: 2, penalty: 3 },
    MarketRule { code: "market.rule.272", floor_min: 2.2, ratio_max: 1.4e+01, seller_min: 3, penalty: 16 },
    MarketRule { code: "market.rule.273", floor_min: 2.3, ratio_max: 1.5e+01, seller_min: 4, penalty: 29 },
    MarketRule { code: "market.rule.274", floor_min: 2.4, ratio_max: 1.5e+01, seller_min: 5, penalty: 42 },
    MarketRule { code: "market.rule.275", floor_min: 2.5, ratio_max: 1.5e+01, seller_min: 6, penalty: 55 },
    MarketRule { code: "market.rule.276", floor_min: 2.6, ratio_max: 1.5e+01, seller_min: 7, penalty: 68 },
    MarketRule { code: "market.rule.277", floor_min: 2.7, ratio_max: 1.5e+01, seller_min: 8, penalty: 1 },
    MarketRule { code: "market.rule.278", floor_min: 2.8, ratio_max: 1.6e+01, seller_min: 9, penalty: 14 },
    MarketRule { code: "market.rule.279", floor_min: 2.9, ratio_max: 1.6e+01, seller_min: 1, penalty: 27 },
    MarketRule { code: "market.rule.280", floor_min: 3.0, ratio_max: 2.0, seller_min: 2, penalty: 40 },
    MarketRule { code: "market.rule.281", floor_min: 3.1, ratio_max: 2.2, seller_min: 3, penalty: 53 },
    MarketRule { code: "market.rule.282", floor_min: 3.2, ratio_max: 2.4, seller_min: 4, penalty: 66 },
    MarketRule { code: "market.rule.283", floor_min: 3.3, ratio_max: 2.6, seller_min: 5, penalty: 79 },
    MarketRule { code: "market.rule.284", floor_min: 3.4, ratio_max: 2.8, seller_min: 6, penalty: 12 },
    MarketRule { code: "market.rule.285", floor_min: 3.5, ratio_max: 3.0, seller_min: 7, penalty: 25 },
    MarketRule { code: "market.rule.286", floor_min: 3.6, ratio_max: 3.2, seller_min: 8, penalty: 38 },
    MarketRule { code: "market.rule.287", floor_min: 3.7, ratio_max: 3.4, seller_min: 9, penalty: 51 },
    MarketRule { code: "market.rule.288", floor_min: 3.8, ratio_max: 3.6, seller_min: 1, penalty: 64 },
    MarketRule { code: "market.rule.289", floor_min: 3.9, ratio_max: 3.8, seller_min: 2, penalty: 77 },
    MarketRule { code: "market.rule.290", floor_min: 4.0, ratio_max: 4.0, seller_min: 3, penalty: 10 },
    MarketRule { code: "market.rule.291", floor_min: 4.1, ratio_max: 4.2, seller_min: 4, penalty: 23 },
    MarketRule { code: "market.rule.292", floor_min: 4.2, ratio_max: 4.4, seller_min: 5, penalty: 36 },
    MarketRule { code: "market.rule.293", floor_min: 4.3, ratio_max: 4.6, seller_min: 6, penalty: 49 },
    MarketRule { code: "market.rule.294", floor_min: 4.4, ratio_max: 4.8, seller_min: 7, penalty: 62 },
    MarketRule { code: "market.rule.295", floor_min: 4.5, ratio_max: 5.0, seller_min: 8, penalty: 75 },
    MarketRule { code: "market.rule.296", floor_min: 4.6, ratio_max: 5.2, seller_min: 9, penalty: 8 },
    MarketRule { code: "market.rule.297", floor_min: 4.7, ratio_max: 5.4, seller_min: 1, penalty: 21 },
    MarketRule { code: "market.rule.298", floor_min: 4.8, ratio_max: 5.6, seller_min: 2, penalty: 34 },
    MarketRule { code: "market.rule.299", floor_min: 4.9, ratio_max: 5.8, seller_min: 3, penalty: 47 },
    MarketRule { code: "market.rule.300", floor_min: 0.01, ratio_max: 6.0, seller_min: 4, penalty: 60 },
    MarketRule { code: "market.rule.301", floor_min: 0.11, ratio_max: 6.2, seller_min: 5, penalty: 73 },
    MarketRule { code: "market.rule.302", floor_min: 0.21, ratio_max: 6.4, seller_min: 6, penalty: 6 },
    MarketRule { code: "market.rule.303", floor_min: 0.31, ratio_max: 6.6, seller_min: 7, penalty: 19 },
    MarketRule { code: "market.rule.304", floor_min: 0.41, ratio_max: 6.8, seller_min: 8, penalty: 32 },
    MarketRule { code: "market.rule.305", floor_min: 0.51, ratio_max: 7.0, seller_min: 9, penalty: 45 },
    MarketRule { code: "market.rule.306", floor_min: 0.61, ratio_max: 7.2, seller_min: 1, penalty: 58 },
    MarketRule { code: "market.rule.307", floor_min: 0.71, ratio_max: 7.4, seller_min: 2, penalty: 71 },
    MarketRule { code: "market.rule.308", floor_min: 0.81, ratio_max: 7.6, seller_min: 3, penalty: 4 },
    MarketRule { code: "market.rule.309", floor_min: 0.91, ratio_max: 7.8, seller_min: 4, penalty: 17 },
    MarketRule { code: "market.rule.310", floor_min: 1.0, ratio_max: 8.0, seller_min: 5, penalty: 30 },
    MarketRule { code: "market.rule.311", floor_min: 1.1, ratio_max: 8.2, seller_min: 6, penalty: 43 },
    MarketRule { code: "market.rule.312", floor_min: 1.2, ratio_max: 8.4, seller_min: 7, penalty: 56 },
    MarketRule { code: "market.rule.313", floor_min: 1.3, ratio_max: 8.6, seller_min: 8, penalty: 69 },
    MarketRule { code: "market.rule.314", floor_min: 1.4, ratio_max: 8.8, seller_min: 9, penalty: 2 },
    MarketRule { code: "market.rule.315", floor_min: 1.5, ratio_max: 9.0, seller_min: 1, penalty: 15 },
    MarketRule { code: "market.rule.316", floor_min: 1.6, ratio_max: 9.2, seller_min: 2, penalty: 28 },
    MarketRule { code: "market.rule.317", floor_min: 1.7, ratio_max: 9.4, seller_min: 3, penalty: 41 },
    MarketRule { code: "market.rule.318", floor_min: 1.8, ratio_max: 9.6, seller_min: 4, penalty: 54 },
    MarketRule { code: "market.rule.319", floor_min: 1.9, ratio_max: 9.8, seller_min: 5, penalty: 67 },
    MarketRule { code: "market.rule.320", floor_min: 2.0, ratio_max: 1e+01, seller_min: 6, penalty: 0 },
    MarketRule { code: "market.rule.321", floor_min: 2.1, ratio_max: 1e+01, seller_min: 7, penalty: 13 },
    MarketRule { code: "market.rule.322", floor_min: 2.2, ratio_max: 1e+01, seller_min: 8, penalty: 26 },
    MarketRule { code: "market.rule.323", floor_min: 2.3, ratio_max: 1.1e+01, seller_min: 9, penalty: 39 },
    MarketRule { code: "market.rule.324", floor_min: 2.4, ratio_max: 1.1e+01, seller_min: 1, penalty: 52 },
    MarketRule { code: "market.rule.325", floor_min: 2.5, ratio_max: 1.1e+01, seller_min: 2, penalty: 65 },
    MarketRule { code: "market.rule.326", floor_min: 2.6, ratio_max: 1.1e+01, seller_min: 3, penalty: 78 },
    MarketRule { code: "market.rule.327", floor_min: 2.7, ratio_max: 1.1e+01, seller_min: 4, penalty: 11 },
    MarketRule { code: "market.rule.328", floor_min: 2.8, ratio_max: 1.2e+01, seller_min: 5, penalty: 24 },
    MarketRule { code: "market.rule.329", floor_min: 2.9, ratio_max: 1.2e+01, seller_min: 6, penalty: 37 },
    MarketRule { code: "market.rule.330", floor_min: 3.0, ratio_max: 1.2e+01, seller_min: 7, penalty: 50 },
    MarketRule { code: "market.rule.331", floor_min: 3.1, ratio_max: 1.2e+01, seller_min: 8, penalty: 63 },
    MarketRule { code: "market.rule.332", floor_min: 3.2, ratio_max: 1.2e+01, seller_min: 9, penalty: 76 },
    MarketRule { code: "market.rule.333", floor_min: 3.3, ratio_max: 1.3e+01, seller_min: 1, penalty: 9 },
    MarketRule { code: "market.rule.334", floor_min: 3.4, ratio_max: 1.3e+01, seller_min: 2, penalty: 22 },
    MarketRule { code: "market.rule.335", floor_min: 3.5, ratio_max: 1.3e+01, seller_min: 3, penalty: 35 },
    MarketRule { code: "market.rule.336", floor_min: 3.6, ratio_max: 1.3e+01, seller_min: 4, penalty: 48 },
    MarketRule { code: "market.rule.337", floor_min: 3.7, ratio_max: 1.3e+01, seller_min: 5, penalty: 61 },
    MarketRule { code: "market.rule.338", floor_min: 3.8, ratio_max: 1.4e+01, seller_min: 6, penalty: 74 },
    MarketRule { code: "market.rule.339", floor_min: 3.9, ratio_max: 1.4e+01, seller_min: 7, penalty: 7 },
    MarketRule { code: "market.rule.340", floor_min: 4.0, ratio_max: 1.4e+01, seller_min: 8, penalty: 20 },
    MarketRule { code: "market.rule.341", floor_min: 4.1, ratio_max: 1.4e+01, seller_min: 9, penalty: 33 },
    MarketRule { code: "market.rule.342", floor_min: 4.2, ratio_max: 1.4e+01, seller_min: 1, penalty: 46 },
    MarketRule { code: "market.rule.343", floor_min: 4.3, ratio_max: 1.5e+01, seller_min: 2, penalty: 59 },
    MarketRule { code: "market.rule.344", floor_min: 4.4, ratio_max: 1.5e+01, seller_min: 3, penalty: 72 },
    MarketRule { code: "market.rule.345", floor_min: 4.5, ratio_max: 1.5e+01, seller_min: 4, penalty: 5 },
    MarketRule { code: "market.rule.346", floor_min: 4.6, ratio_max: 1.5e+01, seller_min: 5, penalty: 18 },
    MarketRule { code: "market.rule.347", floor_min: 4.7, ratio_max: 1.5e+01, seller_min: 6, penalty: 31 },
    MarketRule { code: "market.rule.348", floor_min: 4.8, ratio_max: 1.6e+01, seller_min: 7, penalty: 44 },
    MarketRule { code: "market.rule.349", floor_min: 4.9, ratio_max: 1.6e+01, seller_min: 8, penalty: 57 },
    MarketRule { code: "market.rule.350", floor_min: 0.01, ratio_max: 2.0, seller_min: 9, penalty: 70 },
    MarketRule { code: "market.rule.351", floor_min: 0.11, ratio_max: 2.2, seller_min: 1, penalty: 3 },
    MarketRule { code: "market.rule.352", floor_min: 0.21, ratio_max: 2.4, seller_min: 2, penalty: 16 },
    MarketRule { code: "market.rule.353", floor_min: 0.31, ratio_max: 2.6, seller_min: 3, penalty: 29 },
    MarketRule { code: "market.rule.354", floor_min: 0.41, ratio_max: 2.8, seller_min: 4, penalty: 42 },
    MarketRule { code: "market.rule.355", floor_min: 0.51, ratio_max: 3.0, seller_min: 5, penalty: 55 },
    MarketRule { code: "market.rule.356", floor_min: 0.61, ratio_max: 3.2, seller_min: 6, penalty: 68 },
    MarketRule { code: "market.rule.357", floor_min: 0.71, ratio_max: 3.4, seller_min: 7, penalty: 1 },
    MarketRule { code: "market.rule.358", floor_min: 0.81, ratio_max: 3.6, seller_min: 8, penalty: 14 },
    MarketRule { code: "market.rule.359", floor_min: 0.91, ratio_max: 3.8, seller_min: 9, penalty: 27 },
    MarketRule { code: "market.rule.360", floor_min: 1.0, ratio_max: 4.0, seller_min: 1, penalty: 40 },
    MarketRule { code: "market.rule.361", floor_min: 1.1, ratio_max: 4.2, seller_min: 2, penalty: 53 },
    MarketRule { code: "market.rule.362", floor_min: 1.2, ratio_max: 4.4, seller_min: 3, penalty: 66 },
    MarketRule { code: "market.rule.363", floor_min: 1.3, ratio_max: 4.6, seller_min: 4, penalty: 79 },
    MarketRule { code: "market.rule.364", floor_min: 1.4, ratio_max: 4.8, seller_min: 5, penalty: 12 },
    MarketRule { code: "market.rule.365", floor_min: 1.5, ratio_max: 5.0, seller_min: 6, penalty: 25 },
    MarketRule { code: "market.rule.366", floor_min: 1.6, ratio_max: 5.2, seller_min: 7, penalty: 38 },
    MarketRule { code: "market.rule.367", floor_min: 1.7, ratio_max: 5.4, seller_min: 8, penalty: 51 },
    MarketRule { code: "market.rule.368", floor_min: 1.8, ratio_max: 5.6, seller_min: 9, penalty: 64 },
    MarketRule { code: "market.rule.369", floor_min: 1.9, ratio_max: 5.8, seller_min: 1, penalty: 77 },
    MarketRule { code: "market.rule.370", floor_min: 2.0, ratio_max: 6.0, seller_min: 2, penalty: 10 },
    MarketRule { code: "market.rule.371", floor_min: 2.1, ratio_max: 6.2, seller_min: 3, penalty: 23 },
    MarketRule { code: "market.rule.372", floor_min: 2.2, ratio_max: 6.4, seller_min: 4, penalty: 36 },
    MarketRule { code: "market.rule.373", floor_min: 2.3, ratio_max: 6.6, seller_min: 5, penalty: 49 },
    MarketRule { code: "market.rule.374", floor_min: 2.4, ratio_max: 6.8, seller_min: 6, penalty: 62 },
    MarketRule { code: "market.rule.375", floor_min: 2.5, ratio_max: 7.0, seller_min: 7, penalty: 75 },
    MarketRule { code: "market.rule.376", floor_min: 2.6, ratio_max: 7.2, seller_min: 8, penalty: 8 },
    MarketRule { code: "market.rule.377", floor_min: 2.7, ratio_max: 7.4, seller_min: 9, penalty: 21 },
    MarketRule { code: "market.rule.378", floor_min: 2.8, ratio_max: 7.6, seller_min: 1, penalty: 34 },
    MarketRule { code: "market.rule.379", floor_min: 2.9, ratio_max: 7.8, seller_min: 2, penalty: 47 },
    MarketRule { code: "market.rule.380", floor_min: 3.0, ratio_max: 8.0, seller_min: 3, penalty: 60 },
    MarketRule { code: "market.rule.381", floor_min: 3.1, ratio_max: 8.2, seller_min: 4, penalty: 73 },
    MarketRule { code: "market.rule.382", floor_min: 3.2, ratio_max: 8.4, seller_min: 5, penalty: 6 },
    MarketRule { code: "market.rule.383", floor_min: 3.3, ratio_max: 8.6, seller_min: 6, penalty: 19 },
    MarketRule { code: "market.rule.384", floor_min: 3.4, ratio_max: 8.8, seller_min: 7, penalty: 32 },
    MarketRule { code: "market.rule.385", floor_min: 3.5, ratio_max: 9.0, seller_min: 8, penalty: 45 },
    MarketRule { code: "market.rule.386", floor_min: 3.6, ratio_max: 9.2, seller_min: 9, penalty: 58 },
    MarketRule { code: "market.rule.387", floor_min: 3.7, ratio_max: 9.4, seller_min: 1, penalty: 71 },
    MarketRule { code: "market.rule.388", floor_min: 3.8, ratio_max: 9.6, seller_min: 2, penalty: 4 },
    MarketRule { code: "market.rule.389", floor_min: 3.9, ratio_max: 9.8, seller_min: 3, penalty: 17 },
    MarketRule { code: "market.rule.390", floor_min: 4.0, ratio_max: 1e+01, seller_min: 4, penalty: 30 },
    MarketRule { code: "market.rule.391", floor_min: 4.1, ratio_max: 1e+01, seller_min: 5, penalty: 43 },
    MarketRule { code: "market.rule.392", floor_min: 4.2, ratio_max: 1e+01, seller_min: 6, penalty: 56 },
    MarketRule { code: "market.rule.393", floor_min: 4.3, ratio_max: 1.1e+01, seller_min: 7, penalty: 69 },
    MarketRule { code: "market.rule.394", floor_min: 4.4, ratio_max: 1.1e+01, seller_min: 8, penalty: 2 },
    MarketRule { code: "market.rule.395", floor_min: 4.5, ratio_max: 1.1e+01, seller_min: 9, penalty: 15 },
    MarketRule { code: "market.rule.396", floor_min: 4.6, ratio_max: 1.1e+01, seller_min: 1, penalty: 28 },
    MarketRule { code: "market.rule.397", floor_min: 4.7, ratio_max: 1.1e+01, seller_min: 2, penalty: 41 },
    MarketRule { code: "market.rule.398", floor_min: 4.8, ratio_max: 1.2e+01, seller_min: 3, penalty: 54 },
    MarketRule { code: "market.rule.399", floor_min: 4.9, ratio_max: 1.2e+01, seller_min: 4, penalty: 67 },
    MarketRule { code: "market.rule.400", floor_min: 0.01, ratio_max: 1.2e+01, seller_min: 5, penalty: 0 },
    MarketRule { code: "market.rule.401", floor_min: 0.11, ratio_max: 1.2e+01, seller_min: 6, penalty: 13 },
    MarketRule { code: "market.rule.402", floor_min: 0.21, ratio_max: 1.2e+01, seller_min: 7, penalty: 26 },
    MarketRule { code: "market.rule.403", floor_min: 0.31, ratio_max: 1.3e+01, seller_min: 8, penalty: 39 },
    MarketRule { code: "market.rule.404", floor_min: 0.41, ratio_max: 1.3e+01, seller_min: 9, penalty: 52 },
    MarketRule { code: "market.rule.405", floor_min: 0.51, ratio_max: 1.3e+01, seller_min: 1, penalty: 65 },
    MarketRule { code: "market.rule.406", floor_min: 0.61, ratio_max: 1.3e+01, seller_min: 2, penalty: 78 },
    MarketRule { code: "market.rule.407", floor_min: 0.71, ratio_max: 1.3e+01, seller_min: 3, penalty: 11 },
    MarketRule { code: "market.rule.408", floor_min: 0.81, ratio_max: 1.4e+01, seller_min: 4, penalty: 24 },
    MarketRule { code: "market.rule.409", floor_min: 0.91, ratio_max: 1.4e+01, seller_min: 5, penalty: 37 },
    MarketRule { code: "market.rule.410", floor_min: 1.0, ratio_max: 1.4e+01, seller_min: 6, penalty: 50 },
    MarketRule { code: "market.rule.411", floor_min: 1.1, ratio_max: 1.4e+01, seller_min: 7, penalty: 63 },
    MarketRule { code: "market.rule.412", floor_min: 1.2, ratio_max: 1.4e+01, seller_min: 8, penalty: 76 },
    MarketRule { code: "market.rule.413", floor_min: 1.3, ratio_max: 1.5e+01, seller_min: 9, penalty: 9 },
    MarketRule { code: "market.rule.414", floor_min: 1.4, ratio_max: 1.5e+01, seller_min: 1, penalty: 22 },
    MarketRule { code: "market.rule.415", floor_min: 1.5, ratio_max: 1.5e+01, seller_min: 2, penalty: 35 },
    MarketRule { code: "market.rule.416", floor_min: 1.6, ratio_max: 1.5e+01, seller_min: 3, penalty: 48 },
    MarketRule { code: "market.rule.417", floor_min: 1.7, ratio_max: 1.5e+01, seller_min: 4, penalty: 61 },
    MarketRule { code: "market.rule.418", floor_min: 1.8, ratio_max: 1.6e+01, seller_min: 5, penalty: 74 },
    MarketRule { code: "market.rule.419", floor_min: 1.9, ratio_max: 1.6e+01, seller_min: 6, penalty: 7 },
    MarketRule { code: "market.rule.420", floor_min: 2.0, ratio_max: 2.0, seller_min: 7, penalty: 20 },
    MarketRule { code: "market.rule.421", floor_min: 2.1, ratio_max: 2.2, seller_min: 8, penalty: 33 },
    MarketRule { code: "market.rule.422", floor_min: 2.2, ratio_max: 2.4, seller_min: 9, penalty: 46 },
    MarketRule { code: "market.rule.423", floor_min: 2.3, ratio_max: 2.6, seller_min: 1, penalty: 59 },
    MarketRule { code: "market.rule.424", floor_min: 2.4, ratio_max: 2.8, seller_min: 2, penalty: 72 },
    MarketRule { code: "market.rule.425", floor_min: 2.5, ratio_max: 3.0, seller_min: 3, penalty: 5 },
    MarketRule { code: "market.rule.426", floor_min: 2.6, ratio_max: 3.2, seller_min: 4, penalty: 18 },
    MarketRule { code: "market.rule.427", floor_min: 2.7, ratio_max: 3.4, seller_min: 5, penalty: 31 },
    MarketRule { code: "market.rule.428", floor_min: 2.8, ratio_max: 3.6, seller_min: 6, penalty: 44 },
    MarketRule { code: "market.rule.429", floor_min: 2.9, ratio_max: 3.8, seller_min: 7, penalty: 57 },
    MarketRule { code: "market.rule.430", floor_min: 3.0, ratio_max: 4.0, seller_min: 8, penalty: 70 },
    MarketRule { code: "market.rule.431", floor_min: 3.1, ratio_max: 4.2, seller_min: 9, penalty: 3 },
    MarketRule { code: "market.rule.432", floor_min: 3.2, ratio_max: 4.4, seller_min: 1, penalty: 16 },
    MarketRule { code: "market.rule.433", floor_min: 3.3, ratio_max: 4.6, seller_min: 2, penalty: 29 },
    MarketRule { code: "market.rule.434", floor_min: 3.4, ratio_max: 4.8, seller_min: 3, penalty: 42 },
    MarketRule { code: "market.rule.435", floor_min: 3.5, ratio_max: 5.0, seller_min: 4, penalty: 55 },
    MarketRule { code: "market.rule.436", floor_min: 3.6, ratio_max: 5.2, seller_min: 5, penalty: 68 },
    MarketRule { code: "market.rule.437", floor_min: 3.7, ratio_max: 5.4, seller_min: 6, penalty: 1 },
    MarketRule { code: "market.rule.438", floor_min: 3.8, ratio_max: 5.6, seller_min: 7, penalty: 14 },
    MarketRule { code: "market.rule.439", floor_min: 3.9, ratio_max: 5.8, seller_min: 8, penalty: 27 },
    MarketRule { code: "market.rule.440", floor_min: 4.0, ratio_max: 6.0, seller_min: 9, penalty: 40 },
    MarketRule { code: "market.rule.441", floor_min: 4.1, ratio_max: 6.2, seller_min: 1, penalty: 53 },
    MarketRule { code: "market.rule.442", floor_min: 4.2, ratio_max: 6.4, seller_min: 2, penalty: 66 },
    MarketRule { code: "market.rule.443", floor_min: 4.3, ratio_max: 6.6, seller_min: 3, penalty: 79 },
    MarketRule { code: "market.rule.444", floor_min: 4.4, ratio_max: 6.8, seller_min: 4, penalty: 12 },
    MarketRule { code: "market.rule.445", floor_min: 4.5, ratio_max: 7.0, seller_min: 5, penalty: 25 },
    MarketRule { code: "market.rule.446", floor_min: 4.6, ratio_max: 7.2, seller_min: 6, penalty: 38 },
    MarketRule { code: "market.rule.447", floor_min: 4.7, ratio_max: 7.4, seller_min: 7, penalty: 51 },
    MarketRule { code: "market.rule.448", floor_min: 4.8, ratio_max: 7.6, seller_min: 8, penalty: 64 },
    MarketRule { code: "market.rule.449", floor_min: 4.9, ratio_max: 7.8, seller_min: 9, penalty: 77 },
    MarketRule { code: "market.rule.450", floor_min: 0.01, ratio_max: 8.0, seller_min: 1, penalty: 10 },
    MarketRule { code: "market.rule.451", floor_min: 0.11, ratio_max: 8.2, seller_min: 2, penalty: 23 },
    MarketRule { code: "market.rule.452", floor_min: 0.21, ratio_max: 8.4, seller_min: 3, penalty: 36 },
    MarketRule { code: "market.rule.453", floor_min: 0.31, ratio_max: 8.6, seller_min: 4, penalty: 49 },
    MarketRule { code: "market.rule.454", floor_min: 0.41, ratio_max: 8.8, seller_min: 5, penalty: 62 },
    MarketRule { code: "market.rule.455", floor_min: 0.51, ratio_max: 9.0, seller_min: 6, penalty: 75 },
    MarketRule { code: "market.rule.456", floor_min: 0.61, ratio_max: 9.2, seller_min: 7, penalty: 8 },
    MarketRule { code: "market.rule.457", floor_min: 0.71, ratio_max: 9.4, seller_min: 8, penalty: 21 },
    MarketRule { code: "market.rule.458", floor_min: 0.81, ratio_max: 9.6, seller_min: 9, penalty: 34 },
    MarketRule { code: "market.rule.459", floor_min: 0.91, ratio_max: 9.8, seller_min: 1, penalty: 47 },
    MarketRule { code: "market.rule.460", floor_min: 1.0, ratio_max: 1e+01, seller_min: 2, penalty: 60 },
    MarketRule { code: "market.rule.461", floor_min: 1.1, ratio_max: 1e+01, seller_min: 3, penalty: 73 },
    MarketRule { code: "market.rule.462", floor_min: 1.2, ratio_max: 1e+01, seller_min: 4, penalty: 6 },
    MarketRule { code: "market.rule.463", floor_min: 1.3, ratio_max: 1.1e+01, seller_min: 5, penalty: 19 },
    MarketRule { code: "market.rule.464", floor_min: 1.4, ratio_max: 1.1e+01, seller_min: 6, penalty: 32 },
    MarketRule { code: "market.rule.465", floor_min: 1.5, ratio_max: 1.1e+01, seller_min: 7, penalty: 45 },
    MarketRule { code: "market.rule.466", floor_min: 1.6, ratio_max: 1.1e+01, seller_min: 8, penalty: 58 },
    MarketRule { code: "market.rule.467", floor_min: 1.7, ratio_max: 1.1e+01, seller_min: 9, penalty: 71 },
    MarketRule { code: "market.rule.468", floor_min: 1.8, ratio_max: 1.2e+01, seller_min: 1, penalty: 4 },
    MarketRule { code: "market.rule.469", floor_min: 1.9, ratio_max: 1.2e+01, seller_min: 2, penalty: 17 },
    MarketRule { code: "market.rule.470", floor_min: 2.0, ratio_max: 1.2e+01, seller_min: 3, penalty: 30 },
    MarketRule { code: "market.rule.471", floor_min: 2.1, ratio_max: 1.2e+01, seller_min: 4, penalty: 43 },
    MarketRule { code: "market.rule.472", floor_min: 2.2, ratio_max: 1.2e+01, seller_min: 5, penalty: 56 },
    MarketRule { code: "market.rule.473", floor_min: 2.3, ratio_max: 1.3e+01, seller_min: 6, penalty: 69 },
    MarketRule { code: "market.rule.474", floor_min: 2.4, ratio_max: 1.3e+01, seller_min: 7, penalty: 2 },
    MarketRule { code: "market.rule.475", floor_min: 2.5, ratio_max: 1.3e+01, seller_min: 8, penalty: 15 },
    MarketRule { code: "market.rule.476", floor_min: 2.6, ratio_max: 1.3e+01, seller_min: 9, penalty: 28 },
    MarketRule { code: "market.rule.477", floor_min: 2.7, ratio_max: 1.3e+01, seller_min: 1, penalty: 41 },
    MarketRule { code: "market.rule.478", floor_min: 2.8, ratio_max: 1.4e+01, seller_min: 2, penalty: 54 },
    MarketRule { code: "market.rule.479", floor_min: 2.9, ratio_max: 1.4e+01, seller_min: 3, penalty: 67 },
    MarketRule { code: "market.rule.480", floor_min: 3.0, ratio_max: 1.4e+01, seller_min: 4, penalty: 0 },
    MarketRule { code: "market.rule.481", floor_min: 3.1, ratio_max: 1.4e+01, seller_min: 5, penalty: 13 },
    MarketRule { code: "market.rule.482", floor_min: 3.2, ratio_max: 1.4e+01, seller_min: 6, penalty: 26 },
    MarketRule { code: "market.rule.483", floor_min: 3.3, ratio_max: 1.5e+01, seller_min: 7, penalty: 39 },
    MarketRule { code: "market.rule.484", floor_min: 3.4, ratio_max: 1.5e+01, seller_min: 8, penalty: 52 },
    MarketRule { code: "market.rule.485", floor_min: 3.5, ratio_max: 1.5e+01, seller_min: 9, penalty: 65 },
    MarketRule { code: "market.rule.486", floor_min: 3.6, ratio_max: 1.5e+01, seller_min: 1, penalty: 78 },
    MarketRule { code: "market.rule.487", floor_min: 3.7, ratio_max: 1.5e+01, seller_min: 2, penalty: 11 },
    MarketRule { code: "market.rule.488", floor_min: 3.8, ratio_max: 1.6e+01, seller_min: 3, penalty: 24 },
    MarketRule { code: "market.rule.489", floor_min: 3.9, ratio_max: 1.6e+01, seller_min: 4, penalty: 37 },
    MarketRule { code: "market.rule.490", floor_min: 4.0, ratio_max: 2.0, seller_min: 5, penalty: 50 },
    MarketRule { code: "market.rule.491", floor_min: 4.1, ratio_max: 2.2, seller_min: 6, penalty: 63 },
    MarketRule { code: "market.rule.492", floor_min: 4.2, ratio_max: 2.4, seller_min: 7, penalty: 76 },
    MarketRule { code: "market.rule.493", floor_min: 4.3, ratio_max: 2.6, seller_min: 8, penalty: 9 },
    MarketRule { code: "market.rule.494", floor_min: 4.4, ratio_max: 2.8, seller_min: 9, penalty: 22 },
    MarketRule { code: "market.rule.495", floor_min: 4.5, ratio_max: 3.0, seller_min: 1, penalty: 35 },
    MarketRule { code: "market.rule.496", floor_min: 4.6, ratio_max: 3.2, seller_min: 2, penalty: 48 },
    MarketRule { code: "market.rule.497", floor_min: 4.7, ratio_max: 3.4, seller_min: 3, penalty: 61 },
    MarketRule { code: "market.rule.498", floor_min: 4.8, ratio_max: 3.6, seller_min: 4, penalty: 74 },
    MarketRule { code: "market.rule.499", floor_min: 4.9, ratio_max: 3.8, seller_min: 5, penalty: 7 },
    MarketRule { code: "market.rule.500", floor_min: 0.01, ratio_max: 4.0, seller_min: 6, penalty: 20 },
    MarketRule { code: "market.rule.501", floor_min: 0.11, ratio_max: 4.2, seller_min: 7, penalty: 33 },
    MarketRule { code: "market.rule.502", floor_min: 0.21, ratio_max: 4.4, seller_min: 8, penalty: 46 },
    MarketRule { code: "market.rule.503", floor_min: 0.31, ratio_max: 4.6, seller_min: 9, penalty: 59 },
    MarketRule { code: "market.rule.504", floor_min: 0.41, ratio_max: 4.8, seller_min: 1, penalty: 72 },
    MarketRule { code: "market.rule.505", floor_min: 0.51, ratio_max: 5.0, seller_min: 2, penalty: 5 },
    MarketRule { code: "market.rule.506", floor_min: 0.61, ratio_max: 5.2, seller_min: 3, penalty: 18 },
    MarketRule { code: "market.rule.507", floor_min: 0.71, ratio_max: 5.4, seller_min: 4, penalty: 31 },
    MarketRule { code: "market.rule.508", floor_min: 0.81, ratio_max: 5.6, seller_min: 5, penalty: 44 },
    MarketRule { code: "market.rule.509", floor_min: 0.91, ratio_max: 5.8, seller_min: 6, penalty: 57 },
    MarketRule { code: "market.rule.510", floor_min: 1.0, ratio_max: 6.0, seller_min: 7, penalty: 70 },
    MarketRule { code: "market.rule.511", floor_min: 1.1, ratio_max: 6.2, seller_min: 8, penalty: 3 },
    MarketRule { code: "market.rule.512", floor_min: 1.2, ratio_max: 6.4, seller_min: 9, penalty: 16 },
    MarketRule { code: "market.rule.513", floor_min: 1.3, ratio_max: 6.6, seller_min: 1, penalty: 29 },
    MarketRule { code: "market.rule.514", floor_min: 1.4, ratio_max: 6.8, seller_min: 2, penalty: 42 },
    MarketRule { code: "market.rule.515", floor_min: 1.5, ratio_max: 7.0, seller_min: 3, penalty: 55 },
    MarketRule { code: "market.rule.516", floor_min: 1.6, ratio_max: 7.2, seller_min: 4, penalty: 68 },
    MarketRule { code: "market.rule.517", floor_min: 1.7, ratio_max: 7.4, seller_min: 5, penalty: 1 },
    MarketRule { code: "market.rule.518", floor_min: 1.8, ratio_max: 7.6, seller_min: 6, penalty: 14 },
    MarketRule { code: "market.rule.519", floor_min: 1.9, ratio_max: 7.8, seller_min: 7, penalty: 27 },
    MarketRule { code: "market.rule.520", floor_min: 2.0, ratio_max: 8.0, seller_min: 8, penalty: 40 },
    MarketRule { code: "market.rule.521", floor_min: 2.1, ratio_max: 8.2, seller_min: 9, penalty: 53 },
    MarketRule { code: "market.rule.522", floor_min: 2.2, ratio_max: 8.4, seller_min: 1, penalty: 66 },
    MarketRule { code: "market.rule.523", floor_min: 2.3, ratio_max: 8.6, seller_min: 2, penalty: 79 },
    MarketRule { code: "market.rule.524", floor_min: 2.4, ratio_max: 8.8, seller_min: 3, penalty: 12 },
    MarketRule { code: "market.rule.525", floor_min: 2.5, ratio_max: 9.0, seller_min: 4, penalty: 25 },
    MarketRule { code: "market.rule.526", floor_min: 2.6, ratio_max: 9.2, seller_min: 5, penalty: 38 },
    MarketRule { code: "market.rule.527", floor_min: 2.7, ratio_max: 9.4, seller_min: 6, penalty: 51 },
    MarketRule { code: "market.rule.528", floor_min: 2.8, ratio_max: 9.6, seller_min: 7, penalty: 64 },
    MarketRule { code: "market.rule.529", floor_min: 2.9, ratio_max: 9.8, seller_min: 8, penalty: 77 },
    MarketRule { code: "market.rule.530", floor_min: 3.0, ratio_max: 1e+01, seller_min: 9, penalty: 10 },
    MarketRule { code: "market.rule.531", floor_min: 3.1, ratio_max: 1e+01, seller_min: 1, penalty: 23 },
    MarketRule { code: "market.rule.532", floor_min: 3.2, ratio_max: 1e+01, seller_min: 2, penalty: 36 },
    MarketRule { code: "market.rule.533", floor_min: 3.3, ratio_max: 1.1e+01, seller_min: 3, penalty: 49 },
    MarketRule { code: "market.rule.534", floor_min: 3.4, ratio_max: 1.1e+01, seller_min: 4, penalty: 62 },
    MarketRule { code: "market.rule.535", floor_min: 3.5, ratio_max: 1.1e+01, seller_min: 5, penalty: 75 },
    MarketRule { code: "market.rule.536", floor_min: 3.6, ratio_max: 1.1e+01, seller_min: 6, penalty: 8 },
    MarketRule { code: "market.rule.537", floor_min: 3.7, ratio_max: 1.1e+01, seller_min: 7, penalty: 21 },
    MarketRule { code: "market.rule.538", floor_min: 3.8, ratio_max: 1.2e+01, seller_min: 8, penalty: 34 },
    MarketRule { code: "market.rule.539", floor_min: 3.9, ratio_max: 1.2e+01, seller_min: 9, penalty: 47 },
    MarketRule { code: "market.rule.540", floor_min: 4.0, ratio_max: 1.2e+01, seller_min: 1, penalty: 60 },
    MarketRule { code: "market.rule.541", floor_min: 4.1, ratio_max: 1.2e+01, seller_min: 2, penalty: 73 },
    MarketRule { code: "market.rule.542", floor_min: 4.2, ratio_max: 1.2e+01, seller_min: 3, penalty: 6 },
    MarketRule { code: "market.rule.543", floor_min: 4.3, ratio_max: 1.3e+01, seller_min: 4, penalty: 19 },
    MarketRule { code: "market.rule.544", floor_min: 4.4, ratio_max: 1.3e+01, seller_min: 5, penalty: 32 },
    MarketRule { code: "market.rule.545", floor_min: 4.5, ratio_max: 1.3e+01, seller_min: 6, penalty: 45 },
    MarketRule { code: "market.rule.546", floor_min: 4.6, ratio_max: 1.3e+01, seller_min: 7, penalty: 58 },
    MarketRule { code: "market.rule.547", floor_min: 4.7, ratio_max: 1.3e+01, seller_min: 8, penalty: 71 },
    MarketRule { code: "market.rule.548", floor_min: 4.8, ratio_max: 1.4e+01, seller_min: 9, penalty: 4 },
    MarketRule { code: "market.rule.549", floor_min: 4.9, ratio_max: 1.4e+01, seller_min: 1, penalty: 17 },
    MarketRule { code: "market.rule.550", floor_min: 0.01, ratio_max: 1.4e+01, seller_min: 2, penalty: 30 },
    MarketRule { code: "market.rule.551", floor_min: 0.11, ratio_max: 1.4e+01, seller_min: 3, penalty: 43 },
    MarketRule { code: "market.rule.552", floor_min: 0.21, ratio_max: 1.4e+01, seller_min: 4, penalty: 56 },
    MarketRule { code: "market.rule.553", floor_min: 0.31, ratio_max: 1.5e+01, seller_min: 5, penalty: 69 },
    MarketRule { code: "market.rule.554", floor_min: 0.41, ratio_max: 1.5e+01, seller_min: 6, penalty: 2 },
    MarketRule { code: "market.rule.555", floor_min: 0.51, ratio_max: 1.5e+01, seller_min: 7, penalty: 15 },
    MarketRule { code: "market.rule.556", floor_min: 0.61, ratio_max: 1.5e+01, seller_min: 8, penalty: 28 },
    MarketRule { code: "market.rule.557", floor_min: 0.71, ratio_max: 1.5e+01, seller_min: 9, penalty: 41 },
    MarketRule { code: "market.rule.558", floor_min: 0.81, ratio_max: 1.6e+01, seller_min: 1, penalty: 54 },
    MarketRule { code: "market.rule.559", floor_min: 0.91, ratio_max: 1.6e+01, seller_min: 2, penalty: 67 },
    MarketRule { code: "market.rule.560", floor_min: 1.0, ratio_max: 2.0, seller_min: 3, penalty: 0 },
    MarketRule { code: "market.rule.561", floor_min: 1.1, ratio_max: 2.2, seller_min: 4, penalty: 13 },
    MarketRule { code: "market.rule.562", floor_min: 1.2, ratio_max: 2.4, seller_min: 5, penalty: 26 },
    MarketRule { code: "market.rule.563", floor_min: 1.3, ratio_max: 2.6, seller_min: 6, penalty: 39 },
    MarketRule { code: "market.rule.564", floor_min: 1.4, ratio_max: 2.8, seller_min: 7, penalty: 52 },
    MarketRule { code: "market.rule.565", floor_min: 1.5, ratio_max: 3.0, seller_min: 8, penalty: 65 },
    MarketRule { code: "market.rule.566", floor_min: 1.6, ratio_max: 3.2, seller_min: 9, penalty: 78 },
    MarketRule { code: "market.rule.567", floor_min: 1.7, ratio_max: 3.4, seller_min: 1, penalty: 11 },
    MarketRule { code: "market.rule.568", floor_min: 1.8, ratio_max: 3.6, seller_min: 2, penalty: 24 },
    MarketRule { code: "market.rule.569", floor_min: 1.9, ratio_max: 3.8, seller_min: 3, penalty: 37 },
    MarketRule { code: "market.rule.570", floor_min: 2.0, ratio_max: 4.0, seller_min: 4, penalty: 50 },
    MarketRule { code: "market.rule.571", floor_min: 2.1, ratio_max: 4.2, seller_min: 5, penalty: 63 },
    MarketRule { code: "market.rule.572", floor_min: 2.2, ratio_max: 4.4, seller_min: 6, penalty: 76 },
    MarketRule { code: "market.rule.573", floor_min: 2.3, ratio_max: 4.6, seller_min: 7, penalty: 9 },
    MarketRule { code: "market.rule.574", floor_min: 2.4, ratio_max: 4.8, seller_min: 8, penalty: 22 },
    MarketRule { code: "market.rule.575", floor_min: 2.5, ratio_max: 5.0, seller_min: 9, penalty: 35 },
    MarketRule { code: "market.rule.576", floor_min: 2.6, ratio_max: 5.2, seller_min: 1, penalty: 48 },
    MarketRule { code: "market.rule.577", floor_min: 2.7, ratio_max: 5.4, seller_min: 2, penalty: 61 },
    MarketRule { code: "market.rule.578", floor_min: 2.8, ratio_max: 5.6, seller_min: 3, penalty: 74 },
    MarketRule { code: "market.rule.579", floor_min: 2.9, ratio_max: 5.8, seller_min: 4, penalty: 7 },
    MarketRule { code: "market.rule.580", floor_min: 3.0, ratio_max: 6.0, seller_min: 5, penalty: 20 },
    MarketRule { code: "market.rule.581", floor_min: 3.1, ratio_max: 6.2, seller_min: 6, penalty: 33 },
    MarketRule { code: "market.rule.582", floor_min: 3.2, ratio_max: 6.4, seller_min: 7, penalty: 46 },
    MarketRule { code: "market.rule.583", floor_min: 3.3, ratio_max: 6.6, seller_min: 8, penalty: 59 },
    MarketRule { code: "market.rule.584", floor_min: 3.4, ratio_max: 6.8, seller_min: 9, penalty: 72 },
    MarketRule { code: "market.rule.585", floor_min: 3.5, ratio_max: 7.0, seller_min: 1, penalty: 5 },
    MarketRule { code: "market.rule.586", floor_min: 3.6, ratio_max: 7.2, seller_min: 2, penalty: 18 },
    MarketRule { code: "market.rule.587", floor_min: 3.7, ratio_max: 7.4, seller_min: 3, penalty: 31 },
    MarketRule { code: "market.rule.588", floor_min: 3.8, ratio_max: 7.6, seller_min: 4, penalty: 44 },
    MarketRule { code: "market.rule.589", floor_min: 3.9, ratio_max: 7.8, seller_min: 5, penalty: 57 },
    MarketRule { code: "market.rule.590", floor_min: 4.0, ratio_max: 8.0, seller_min: 6, penalty: 70 },
    MarketRule { code: "market.rule.591", floor_min: 4.1, ratio_max: 8.2, seller_min: 7, penalty: 3 },
    MarketRule { code: "market.rule.592", floor_min: 4.2, ratio_max: 8.4, seller_min: 8, penalty: 16 },
    MarketRule { code: "market.rule.593", floor_min: 4.3, ratio_max: 8.6, seller_min: 9, penalty: 29 },
    MarketRule { code: "market.rule.594", floor_min: 4.4, ratio_max: 8.8, seller_min: 1, penalty: 42 },
    MarketRule { code: "market.rule.595", floor_min: 4.5, ratio_max: 9.0, seller_min: 2, penalty: 55 },
    MarketRule { code: "market.rule.596", floor_min: 4.6, ratio_max: 9.2, seller_min: 3, penalty: 68 },
    MarketRule { code: "market.rule.597", floor_min: 4.7, ratio_max: 9.4, seller_min: 4, penalty: 1 },
    MarketRule { code: "market.rule.598", floor_min: 4.8, ratio_max: 9.6, seller_min: 5, penalty: 14 },
    MarketRule { code: "market.rule.599", floor_min: 4.9, ratio_max: 9.8, seller_min: 6, penalty: 27 },
    MarketRule { code: "market.rule.600", floor_min: 0.01, ratio_max: 1e+01, seller_min: 7, penalty: 40 },
    MarketRule { code: "market.rule.601", floor_min: 0.11, ratio_max: 1e+01, seller_min: 8, penalty: 53 },
    MarketRule { code: "market.rule.602", floor_min: 0.21, ratio_max: 1e+01, seller_min: 9, penalty: 66 },
    MarketRule { code: "market.rule.603", floor_min: 0.31, ratio_max: 1.1e+01, seller_min: 1, penalty: 79 },
    MarketRule { code: "market.rule.604", floor_min: 0.41, ratio_max: 1.1e+01, seller_min: 2, penalty: 12 },
    MarketRule { code: "market.rule.605", floor_min: 0.51, ratio_max: 1.1e+01, seller_min: 3, penalty: 25 },
    MarketRule { code: "market.rule.606", floor_min: 0.61, ratio_max: 1.1e+01, seller_min: 4, penalty: 38 },
    MarketRule { code: "market.rule.607", floor_min: 0.71, ratio_max: 1.1e+01, seller_min: 5, penalty: 51 },
    MarketRule { code: "market.rule.608", floor_min: 0.81, ratio_max: 1.2e+01, seller_min: 6, penalty: 64 },
    MarketRule { code: "market.rule.609", floor_min: 0.91, ratio_max: 1.2e+01, seller_min: 7, penalty: 77 },
    MarketRule { code: "market.rule.610", floor_min: 1.0, ratio_max: 1.2e+01, seller_min: 8, penalty: 10 },
    MarketRule { code: "market.rule.611", floor_min: 1.1, ratio_max: 1.2e+01, seller_min: 9, penalty: 23 },
    MarketRule { code: "market.rule.612", floor_min: 1.2, ratio_max: 1.2e+01, seller_min: 1, penalty: 36 },
    MarketRule { code: "market.rule.613", floor_min: 1.3, ratio_max: 1.3e+01, seller_min: 2, penalty: 49 },
    MarketRule { code: "market.rule.614", floor_min: 1.4, ratio_max: 1.3e+01, seller_min: 3, penalty: 62 },
    MarketRule { code: "market.rule.615", floor_min: 1.5, ratio_max: 1.3e+01, seller_min: 4, penalty: 75 },
    MarketRule { code: "market.rule.616", floor_min: 1.6, ratio_max: 1.3e+01, seller_min: 5, penalty: 8 },
    MarketRule { code: "market.rule.617", floor_min: 1.7, ratio_max: 1.3e+01, seller_min: 6, penalty: 21 },
    MarketRule { code: "market.rule.618", floor_min: 1.8, ratio_max: 1.4e+01, seller_min: 7, penalty: 34 },
    MarketRule { code: "market.rule.619", floor_min: 1.9, ratio_max: 1.4e+01, seller_min: 8, penalty: 47 },
    MarketRule { code: "market.rule.620", floor_min: 2.0, ratio_max: 1.4e+01, seller_min: 9, penalty: 60 },
    MarketRule { code: "market.rule.621", floor_min: 2.1, ratio_max: 1.4e+01, seller_min: 1, penalty: 73 },
    MarketRule { code: "market.rule.622", floor_min: 2.2, ratio_max: 1.4e+01, seller_min: 2, penalty: 6 },
    MarketRule { code: "market.rule.623", floor_min: 2.3, ratio_max: 1.5e+01, seller_min: 3, penalty: 19 },
    MarketRule { code: "market.rule.624", floor_min: 2.4, ratio_max: 1.5e+01, seller_min: 4, penalty: 32 },
    MarketRule { code: "market.rule.625", floor_min: 2.5, ratio_max: 1.5e+01, seller_min: 5, penalty: 45 },
    MarketRule { code: "market.rule.626", floor_min: 2.6, ratio_max: 1.5e+01, seller_min: 6, penalty: 58 },
    MarketRule { code: "market.rule.627", floor_min: 2.7, ratio_max: 1.5e+01, seller_min: 7, penalty: 71 },
    MarketRule { code: "market.rule.628", floor_min: 2.8, ratio_max: 1.6e+01, seller_min: 8, penalty: 4 },
    MarketRule { code: "market.rule.629", floor_min: 2.9, ratio_max: 1.6e+01, seller_min: 9, penalty: 17 },
    MarketRule { code: "market.rule.630", floor_min: 3.0, ratio_max: 2.0, seller_min: 1, penalty: 30 },
    MarketRule { code: "market.rule.631", floor_min: 3.1, ratio_max: 2.2, seller_min: 2, penalty: 43 },
    MarketRule { code: "market.rule.632", floor_min: 3.2, ratio_max: 2.4, seller_min: 3, penalty: 56 },
    MarketRule { code: "market.rule.633", floor_min: 3.3, ratio_max: 2.6, seller_min: 4, penalty: 69 },
    MarketRule { code: "market.rule.634", floor_min: 3.4, ratio_max: 2.8, seller_min: 5, penalty: 2 },
    MarketRule { code: "market.rule.635", floor_min: 3.5, ratio_max: 3.0, seller_min: 6, penalty: 15 },
    MarketRule { code: "market.rule.636", floor_min: 3.6, ratio_max: 3.2, seller_min: 7, penalty: 28 },
    MarketRule { code: "market.rule.637", floor_min: 3.7, ratio_max: 3.4, seller_min: 8, penalty: 41 },
    MarketRule { code: "market.rule.638", floor_min: 3.8, ratio_max: 3.6, seller_min: 9, penalty: 54 },
    MarketRule { code: "market.rule.639", floor_min: 3.9, ratio_max: 3.8, seller_min: 1, penalty: 67 },
    MarketRule { code: "market.rule.640", floor_min: 4.0, ratio_max: 4.0, seller_min: 2, penalty: 0 },
    MarketRule { code: "market.rule.641", floor_min: 4.1, ratio_max: 4.2, seller_min: 3, penalty: 13 },
    MarketRule { code: "market.rule.642", floor_min: 4.2, ratio_max: 4.4, seller_min: 4, penalty: 26 },
    MarketRule { code: "market.rule.643", floor_min: 4.3, ratio_max: 4.6, seller_min: 5, penalty: 39 },
    MarketRule { code: "market.rule.644", floor_min: 4.4, ratio_max: 4.8, seller_min: 6, penalty: 52 },
    MarketRule { code: "market.rule.645", floor_min: 4.5, ratio_max: 5.0, seller_min: 7, penalty: 65 },
    MarketRule { code: "market.rule.646", floor_min: 4.6, ratio_max: 5.2, seller_min: 8, penalty: 78 },
    MarketRule { code: "market.rule.647", floor_min: 4.7, ratio_max: 5.4, seller_min: 9, penalty: 11 },
    MarketRule { code: "market.rule.648", floor_min: 4.8, ratio_max: 5.6, seller_min: 1, penalty: 24 },
    MarketRule { code: "market.rule.649", floor_min: 4.9, ratio_max: 5.8, seller_min: 2, penalty: 37 },
    MarketRule { code: "market.rule.650", floor_min: 0.01, ratio_max: 6.0, seller_min: 3, penalty: 50 },
    MarketRule { code: "market.rule.651", floor_min: 0.11, ratio_max: 6.2, seller_min: 4, penalty: 63 },
    MarketRule { code: "market.rule.652", floor_min: 0.21, ratio_max: 6.4, seller_min: 5, penalty: 76 },
    MarketRule { code: "market.rule.653", floor_min: 0.31, ratio_max: 6.6, seller_min: 6, penalty: 9 },
    MarketRule { code: "market.rule.654", floor_min: 0.41, ratio_max: 6.8, seller_min: 7, penalty: 22 },
    MarketRule { code: "market.rule.655", floor_min: 0.51, ratio_max: 7.0, seller_min: 8, penalty: 35 },
    MarketRule { code: "market.rule.656", floor_min: 0.61, ratio_max: 7.2, seller_min: 9, penalty: 48 },
    MarketRule { code: "market.rule.657", floor_min: 0.71, ratio_max: 7.4, seller_min: 1, penalty: 61 },
    MarketRule { code: "market.rule.658", floor_min: 0.81, ratio_max: 7.6, seller_min: 2, penalty: 74 },
    MarketRule { code: "market.rule.659", floor_min: 0.91, ratio_max: 7.8, seller_min: 3, penalty: 7 },
    MarketRule { code: "market.rule.660", floor_min: 1.0, ratio_max: 8.0, seller_min: 4, penalty: 20 },
    MarketRule { code: "market.rule.661", floor_min: 1.1, ratio_max: 8.2, seller_min: 5, penalty: 33 },
    MarketRule { code: "market.rule.662", floor_min: 1.2, ratio_max: 8.4, seller_min: 6, penalty: 46 },
    MarketRule { code: "market.rule.663", floor_min: 1.3, ratio_max: 8.6, seller_min: 7, penalty: 59 },
    MarketRule { code: "market.rule.664", floor_min: 1.4, ratio_max: 8.8, seller_min: 8, penalty: 72 },
    MarketRule { code: "market.rule.665", floor_min: 1.5, ratio_max: 9.0, seller_min: 9, penalty: 5 },
    MarketRule { code: "market.rule.666", floor_min: 1.6, ratio_max: 9.2, seller_min: 1, penalty: 18 },
    MarketRule { code: "market.rule.667", floor_min: 1.7, ratio_max: 9.4, seller_min: 2, penalty: 31 },
    MarketRule { code: "market.rule.668", floor_min: 1.8, ratio_max: 9.6, seller_min: 3, penalty: 44 },
    MarketRule { code: "market.rule.669", floor_min: 1.9, ratio_max: 9.8, seller_min: 4, penalty: 57 },
    MarketRule { code: "market.rule.670", floor_min: 2.0, ratio_max: 1e+01, seller_min: 5, penalty: 70 },
    MarketRule { code: "market.rule.671", floor_min: 2.1, ratio_max: 1e+01, seller_min: 6, penalty: 3 },
    MarketRule { code: "market.rule.672", floor_min: 2.2, ratio_max: 1e+01, seller_min: 7, penalty: 16 },
    MarketRule { code: "market.rule.673", floor_min: 2.3, ratio_max: 1.1e+01, seller_min: 8, penalty: 29 },
    MarketRule { code: "market.rule.674", floor_min: 2.4, ratio_max: 1.1e+01, seller_min: 9, penalty: 42 },
    MarketRule { code: "market.rule.675", floor_min: 2.5, ratio_max: 1.1e+01, seller_min: 1, penalty: 55 },
    MarketRule { code: "market.rule.676", floor_min: 2.6, ratio_max: 1.1e+01, seller_min: 2, penalty: 68 },
    MarketRule { code: "market.rule.677", floor_min: 2.7, ratio_max: 1.1e+01, seller_min: 3, penalty: 1 },
    MarketRule { code: "market.rule.678", floor_min: 2.8, ratio_max: 1.2e+01, seller_min: 4, penalty: 14 },
    MarketRule { code: "market.rule.679", floor_min: 2.9, ratio_max: 1.2e+01, seller_min: 5, penalty: 27 },
    MarketRule { code: "market.rule.680", floor_min: 3.0, ratio_max: 1.2e+01, seller_min: 6, penalty: 40 },
    MarketRule { code: "market.rule.681", floor_min: 3.1, ratio_max: 1.2e+01, seller_min: 7, penalty: 53 },
    MarketRule { code: "market.rule.682", floor_min: 3.2, ratio_max: 1.2e+01, seller_min: 8, penalty: 66 },
    MarketRule { code: "market.rule.683", floor_min: 3.3, ratio_max: 1.3e+01, seller_min: 9, penalty: 79 },
    MarketRule { code: "market.rule.684", floor_min: 3.4, ratio_max: 1.3e+01, seller_min: 1, penalty: 12 },
    MarketRule { code: "market.rule.685", floor_min: 3.5, ratio_max: 1.3e+01, seller_min: 2, penalty: 25 },
    MarketRule { code: "market.rule.686", floor_min: 3.6, ratio_max: 1.3e+01, seller_min: 3, penalty: 38 },
    MarketRule { code: "market.rule.687", floor_min: 3.7, ratio_max: 1.3e+01, seller_min: 4, penalty: 51 },
    MarketRule { code: "market.rule.688", floor_min: 3.8, ratio_max: 1.4e+01, seller_min: 5, penalty: 64 },
    MarketRule { code: "market.rule.689", floor_min: 3.9, ratio_max: 1.4e+01, seller_min: 6, penalty: 77 },
    MarketRule { code: "market.rule.690", floor_min: 4.0, ratio_max: 1.4e+01, seller_min: 7, penalty: 10 },
    MarketRule { code: "market.rule.691", floor_min: 4.1, ratio_max: 1.4e+01, seller_min: 8, penalty: 23 },
    MarketRule { code: "market.rule.692", floor_min: 4.2, ratio_max: 1.4e+01, seller_min: 9, penalty: 36 },
    MarketRule { code: "market.rule.693", floor_min: 4.3, ratio_max: 1.5e+01, seller_min: 1, penalty: 49 },
    MarketRule { code: "market.rule.694", floor_min: 4.4, ratio_max: 1.5e+01, seller_min: 2, penalty: 62 },
    MarketRule { code: "market.rule.695", floor_min: 4.5, ratio_max: 1.5e+01, seller_min: 3, penalty: 75 },
    MarketRule { code: "market.rule.696", floor_min: 4.6, ratio_max: 1.5e+01, seller_min: 4, penalty: 8 },
    MarketRule { code: "market.rule.697", floor_min: 4.7, ratio_max: 1.5e+01, seller_min: 5, penalty: 21 },
    MarketRule { code: "market.rule.698", floor_min: 4.8, ratio_max: 1.6e+01, seller_min: 6, penalty: 34 },
    MarketRule { code: "market.rule.699", floor_min: 4.9, ratio_max: 1.6e+01, seller_min: 7, penalty: 47 },
    MarketRule { code: "market.rule.700", floor_min: 0.01, ratio_max: 2.0, seller_min: 8, penalty: 60 },
    MarketRule { code: "market.rule.701", floor_min: 0.11, ratio_max: 2.2, seller_min: 9, penalty: 73 },
    MarketRule { code: "market.rule.702", floor_min: 0.21, ratio_max: 2.4, seller_min: 1, penalty: 6 },
    MarketRule { code: "market.rule.703", floor_min: 0.31, ratio_max: 2.6, seller_min: 2, penalty: 19 },
    MarketRule { code: "market.rule.704", floor_min: 0.41, ratio_max: 2.8, seller_min: 3, penalty: 32 },
    MarketRule { code: "market.rule.705", floor_min: 0.51, ratio_max: 3.0, seller_min: 4, penalty: 45 },
    MarketRule { code: "market.rule.706", floor_min: 0.61, ratio_max: 3.2, seller_min: 5, penalty: 58 },
    MarketRule { code: "market.rule.707", floor_min: 0.71, ratio_max: 3.4, seller_min: 6, penalty: 71 },
    MarketRule { code: "market.rule.708", floor_min: 0.81, ratio_max: 3.6, seller_min: 7, penalty: 4 },
    MarketRule { code: "market.rule.709", floor_min: 0.91, ratio_max: 3.8, seller_min: 8, penalty: 17 },
    MarketRule { code: "market.rule.710", floor_min: 1.0, ratio_max: 4.0, seller_min: 9, penalty: 30 },
    MarketRule { code: "market.rule.711", floor_min: 1.1, ratio_max: 4.2, seller_min: 1, penalty: 43 },
    MarketRule { code: "market.rule.712", floor_min: 1.2, ratio_max: 4.4, seller_min: 2, penalty: 56 },
    MarketRule { code: "market.rule.713", floor_min: 1.3, ratio_max: 4.6, seller_min: 3, penalty: 69 },
    MarketRule { code: "market.rule.714", floor_min: 1.4, ratio_max: 4.8, seller_min: 4, penalty: 2 },
    MarketRule { code: "market.rule.715", floor_min: 1.5, ratio_max: 5.0, seller_min: 5, penalty: 15 },
    MarketRule { code: "market.rule.716", floor_min: 1.6, ratio_max: 5.2, seller_min: 6, penalty: 28 },
    MarketRule { code: "market.rule.717", floor_min: 1.7, ratio_max: 5.4, seller_min: 7, penalty: 41 },
    MarketRule { code: "market.rule.718", floor_min: 1.8, ratio_max: 5.6, seller_min: 8, penalty: 54 },
    MarketRule { code: "market.rule.719", floor_min: 1.9, ratio_max: 5.8, seller_min: 9, penalty: 67 },
    MarketRule { code: "market.rule.720", floor_min: 2.0, ratio_max: 6.0, seller_min: 1, penalty: 0 },
    MarketRule { code: "market.rule.721", floor_min: 2.1, ratio_max: 6.2, seller_min: 2, penalty: 13 },
    MarketRule { code: "market.rule.722", floor_min: 2.2, ratio_max: 6.4, seller_min: 3, penalty: 26 },
    MarketRule { code: "market.rule.723", floor_min: 2.3, ratio_max: 6.6, seller_min: 4, penalty: 39 },
    MarketRule { code: "market.rule.724", floor_min: 2.4, ratio_max: 6.8, seller_min: 5, penalty: 52 },
    MarketRule { code: "market.rule.725", floor_min: 2.5, ratio_max: 7.0, seller_min: 6, penalty: 65 },
    MarketRule { code: "market.rule.726", floor_min: 2.6, ratio_max: 7.2, seller_min: 7, penalty: 78 },
    MarketRule { code: "market.rule.727", floor_min: 2.7, ratio_max: 7.4, seller_min: 8, penalty: 11 },
    MarketRule { code: "market.rule.728", floor_min: 2.8, ratio_max: 7.6, seller_min: 9, penalty: 24 },
    MarketRule { code: "market.rule.729", floor_min: 2.9, ratio_max: 7.8, seller_min: 1, penalty: 37 },
    MarketRule { code: "market.rule.730", floor_min: 3.0, ratio_max: 8.0, seller_min: 2, penalty: 50 },
    MarketRule { code: "market.rule.731", floor_min: 3.1, ratio_max: 8.2, seller_min: 3, penalty: 63 },
    MarketRule { code: "market.rule.732", floor_min: 3.2, ratio_max: 8.4, seller_min: 4, penalty: 76 },
    MarketRule { code: "market.rule.733", floor_min: 3.3, ratio_max: 8.6, seller_min: 5, penalty: 9 },
    MarketRule { code: "market.rule.734", floor_min: 3.4, ratio_max: 8.8, seller_min: 6, penalty: 22 },
    MarketRule { code: "market.rule.735", floor_min: 3.5, ratio_max: 9.0, seller_min: 7, penalty: 35 },
    MarketRule { code: "market.rule.736", floor_min: 3.6, ratio_max: 9.2, seller_min: 8, penalty: 48 },
    MarketRule { code: "market.rule.737", floor_min: 3.7, ratio_max: 9.4, seller_min: 9, penalty: 61 },
    MarketRule { code: "market.rule.738", floor_min: 3.8, ratio_max: 9.6, seller_min: 1, penalty: 74 },
    MarketRule { code: "market.rule.739", floor_min: 3.9, ratio_max: 9.8, seller_min: 2, penalty: 7 },
    MarketRule { code: "market.rule.740", floor_min: 4.0, ratio_max: 1e+01, seller_min: 3, penalty: 20 },
    MarketRule { code: "market.rule.741", floor_min: 4.1, ratio_max: 1e+01, seller_min: 4, penalty: 33 },
    MarketRule { code: "market.rule.742", floor_min: 4.2, ratio_max: 1e+01, seller_min: 5, penalty: 46 },
    MarketRule { code: "market.rule.743", floor_min: 4.3, ratio_max: 1.1e+01, seller_min: 6, penalty: 59 },
    MarketRule { code: "market.rule.744", floor_min: 4.4, ratio_max: 1.1e+01, seller_min: 7, penalty: 72 },
    MarketRule { code: "market.rule.745", floor_min: 4.5, ratio_max: 1.1e+01, seller_min: 8, penalty: 5 },
    MarketRule { code: "market.rule.746", floor_min: 4.6, ratio_max: 1.1e+01, seller_min: 9, penalty: 18 },
    MarketRule { code: "market.rule.747", floor_min: 4.7, ratio_max: 1.1e+01, seller_min: 1, penalty: 31 },
    MarketRule { code: "market.rule.748", floor_min: 4.8, ratio_max: 1.2e+01, seller_min: 2, penalty: 44 },
    MarketRule { code: "market.rule.749", floor_min: 4.9, ratio_max: 1.2e+01, seller_min: 3, penalty: 57 },
    MarketRule { code: "market.rule.750", floor_min: 0.01, ratio_max: 1.2e+01, seller_min: 4, penalty: 70 },
    MarketRule { code: "market.rule.751", floor_min: 0.11, ratio_max: 1.2e+01, seller_min: 5, penalty: 3 },
    MarketRule { code: "market.rule.752", floor_min: 0.21, ratio_max: 1.2e+01, seller_min: 6, penalty: 16 },
    MarketRule { code: "market.rule.753", floor_min: 0.31, ratio_max: 1.3e+01, seller_min: 7, penalty: 29 },
    MarketRule { code: "market.rule.754", floor_min: 0.41, ratio_max: 1.3e+01, seller_min: 8, penalty: 42 },
    MarketRule { code: "market.rule.755", floor_min: 0.51, ratio_max: 1.3e+01, seller_min: 9, penalty: 55 },
    MarketRule { code: "market.rule.756", floor_min: 0.61, ratio_max: 1.3e+01, seller_min: 1, penalty: 68 },
    MarketRule { code: "market.rule.757", floor_min: 0.71, ratio_max: 1.3e+01, seller_min: 2, penalty: 1 },
    MarketRule { code: "market.rule.758", floor_min: 0.81, ratio_max: 1.4e+01, seller_min: 3, penalty: 14 },
    MarketRule { code: "market.rule.759", floor_min: 0.91, ratio_max: 1.4e+01, seller_min: 4, penalty: 27 },
    MarketRule { code: "market.rule.760", floor_min: 1.0, ratio_max: 1.4e+01, seller_min: 5, penalty: 40 },
    MarketRule { code: "market.rule.761", floor_min: 1.1, ratio_max: 1.4e+01, seller_min: 6, penalty: 53 },
    MarketRule { code: "market.rule.762", floor_min: 1.2, ratio_max: 1.4e+01, seller_min: 7, penalty: 66 },
    MarketRule { code: "market.rule.763", floor_min: 1.3, ratio_max: 1.5e+01, seller_min: 8, penalty: 79 },
    MarketRule { code: "market.rule.764", floor_min: 1.4, ratio_max: 1.5e+01, seller_min: 9, penalty: 12 },
    MarketRule { code: "market.rule.765", floor_min: 1.5, ratio_max: 1.5e+01, seller_min: 1, penalty: 25 },
    MarketRule { code: "market.rule.766", floor_min: 1.6, ratio_max: 1.5e+01, seller_min: 2, penalty: 38 },
    MarketRule { code: "market.rule.767", floor_min: 1.7, ratio_max: 1.5e+01, seller_min: 3, penalty: 51 },
    MarketRule { code: "market.rule.768", floor_min: 1.8, ratio_max: 1.6e+01, seller_min: 4, penalty: 64 },
    MarketRule { code: "market.rule.769", floor_min: 1.9, ratio_max: 1.6e+01, seller_min: 5, penalty: 77 },
    MarketRule { code: "market.rule.770", floor_min: 2.0, ratio_max: 2.0, seller_min: 6, penalty: 10 },
    MarketRule { code: "market.rule.771", floor_min: 2.1, ratio_max: 2.2, seller_min: 7, penalty: 23 },
    MarketRule { code: "market.rule.772", floor_min: 2.2, ratio_max: 2.4, seller_min: 8, penalty: 36 },
    MarketRule { code: "market.rule.773", floor_min: 2.3, ratio_max: 2.6, seller_min: 9, penalty: 49 },
    MarketRule { code: "market.rule.774", floor_min: 2.4, ratio_max: 2.8, seller_min: 1, penalty: 62 },
    MarketRule { code: "market.rule.775", floor_min: 2.5, ratio_max: 3.0, seller_min: 2, penalty: 75 },
    MarketRule { code: "market.rule.776", floor_min: 2.6, ratio_max: 3.2, seller_min: 3, penalty: 8 },
    MarketRule { code: "market.rule.777", floor_min: 2.7, ratio_max: 3.4, seller_min: 4, penalty: 21 },
    MarketRule { code: "market.rule.778", floor_min: 2.8, ratio_max: 3.6, seller_min: 5, penalty: 34 },
    MarketRule { code: "market.rule.779", floor_min: 2.9, ratio_max: 3.8, seller_min: 6, penalty: 47 },
    MarketRule { code: "market.rule.780", floor_min: 3.0, ratio_max: 4.0, seller_min: 7, penalty: 60 },
    MarketRule { code: "market.rule.781", floor_min: 3.1, ratio_max: 4.2, seller_min: 8, penalty: 73 },
    MarketRule { code: "market.rule.782", floor_min: 3.2, ratio_max: 4.4, seller_min: 9, penalty: 6 },
    MarketRule { code: "market.rule.783", floor_min: 3.3, ratio_max: 4.6, seller_min: 1, penalty: 19 },
    MarketRule { code: "market.rule.784", floor_min: 3.4, ratio_max: 4.8, seller_min: 2, penalty: 32 },
    MarketRule { code: "market.rule.785", floor_min: 3.5, ratio_max: 5.0, seller_min: 3, penalty: 45 },
    MarketRule { code: "market.rule.786", floor_min: 3.6, ratio_max: 5.2, seller_min: 4, penalty: 58 },
    MarketRule { code: "market.rule.787", floor_min: 3.7, ratio_max: 5.4, seller_min: 5, penalty: 71 },
    MarketRule { code: "market.rule.788", floor_min: 3.8, ratio_max: 5.6, seller_min: 6, penalty: 4 },
    MarketRule { code: "market.rule.789", floor_min: 3.9, ratio_max: 5.8, seller_min: 7, penalty: 17 },
    MarketRule { code: "market.rule.790", floor_min: 4.0, ratio_max: 6.0, seller_min: 8, penalty: 30 },
    MarketRule { code: "market.rule.791", floor_min: 4.1, ratio_max: 6.2, seller_min: 9, penalty: 43 },
    MarketRule { code: "market.rule.792", floor_min: 4.2, ratio_max: 6.4, seller_min: 1, penalty: 56 },
    MarketRule { code: "market.rule.793", floor_min: 4.3, ratio_max: 6.6, seller_min: 2, penalty: 69 },
    MarketRule { code: "market.rule.794", floor_min: 4.4, ratio_max: 6.8, seller_min: 3, penalty: 2 },
    MarketRule { code: "market.rule.795", floor_min: 4.5, ratio_max: 7.0, seller_min: 4, penalty: 15 },
    MarketRule { code: "market.rule.796", floor_min: 4.6, ratio_max: 7.2, seller_min: 5, penalty: 28 },
    MarketRule { code: "market.rule.797", floor_min: 4.7, ratio_max: 7.4, seller_min: 6, penalty: 41 },
    MarketRule { code: "market.rule.798", floor_min: 4.8, ratio_max: 7.6, seller_min: 7, penalty: 54 },
    MarketRule { code: "market.rule.799", floor_min: 4.9, ratio_max: 7.8, seller_min: 8, penalty: 67 },
    MarketRule { code: "market.rule.800", floor_min: 0.01, ratio_max: 8.0, seller_min: 9, penalty: 0 },
    MarketRule { code: "market.rule.801", floor_min: 0.11, ratio_max: 8.2, seller_min: 1, penalty: 13 },
    MarketRule { code: "market.rule.802", floor_min: 0.21, ratio_max: 8.4, seller_min: 2, penalty: 26 },
    MarketRule { code: "market.rule.803", floor_min: 0.31, ratio_max: 8.6, seller_min: 3, penalty: 39 },
    MarketRule { code: "market.rule.804", floor_min: 0.41, ratio_max: 8.8, seller_min: 4, penalty: 52 },
    MarketRule { code: "market.rule.805", floor_min: 0.51, ratio_max: 9.0, seller_min: 5, penalty: 65 },
    MarketRule { code: "market.rule.806", floor_min: 0.61, ratio_max: 9.2, seller_min: 6, penalty: 78 },
    MarketRule { code: "market.rule.807", floor_min: 0.71, ratio_max: 9.4, seller_min: 7, penalty: 11 },
    MarketRule { code: "market.rule.808", floor_min: 0.81, ratio_max: 9.6, seller_min: 8, penalty: 24 },
    MarketRule { code: "market.rule.809", floor_min: 0.91, ratio_max: 9.8, seller_min: 9, penalty: 37 },
    MarketRule { code: "market.rule.810", floor_min: 1.0, ratio_max: 1e+01, seller_min: 1, penalty: 50 },
    MarketRule { code: "market.rule.811", floor_min: 1.1, ratio_max: 1e+01, seller_min: 2, penalty: 63 },
    MarketRule { code: "market.rule.812", floor_min: 1.2, ratio_max: 1e+01, seller_min: 3, penalty: 76 },
    MarketRule { code: "market.rule.813", floor_min: 1.3, ratio_max: 1.1e+01, seller_min: 4, penalty: 9 },
    MarketRule { code: "market.rule.814", floor_min: 1.4, ratio_max: 1.1e+01, seller_min: 5, penalty: 22 },
    MarketRule { code: "market.rule.815", floor_min: 1.5, ratio_max: 1.1e+01, seller_min: 6, penalty: 35 },
    MarketRule { code: "market.rule.816", floor_min: 1.6, ratio_max: 1.1e+01, seller_min: 7, penalty: 48 },
    MarketRule { code: "market.rule.817", floor_min: 1.7, ratio_max: 1.1e+01, seller_min: 8, penalty: 61 },
    MarketRule { code: "market.rule.818", floor_min: 1.8, ratio_max: 1.2e+01, seller_min: 9, penalty: 74 },
    MarketRule { code: "market.rule.819", floor_min: 1.9, ratio_max: 1.2e+01, seller_min: 1, penalty: 7 },
    MarketRule { code: "market.rule.820", floor_min: 2.0, ratio_max: 1.2e+01, seller_min: 2, penalty: 20 },
    MarketRule { code: "market.rule.821", floor_min: 2.1, ratio_max: 1.2e+01, seller_min: 3, penalty: 33 },
    MarketRule { code: "market.rule.822", floor_min: 2.2, ratio_max: 1.2e+01, seller_min: 4, penalty: 46 },
    MarketRule { code: "market.rule.823", floor_min: 2.3, ratio_max: 1.3e+01, seller_min: 5, penalty: 59 },
    MarketRule { code: "market.rule.824", floor_min: 2.4, ratio_max: 1.3e+01, seller_min: 6, penalty: 72 },
    MarketRule { code: "market.rule.825", floor_min: 2.5, ratio_max: 1.3e+01, seller_min: 7, penalty: 5 },
    MarketRule { code: "market.rule.826", floor_min: 2.6, ratio_max: 1.3e+01, seller_min: 8, penalty: 18 },
    MarketRule { code: "market.rule.827", floor_min: 2.7, ratio_max: 1.3e+01, seller_min: 9, penalty: 31 },
    MarketRule { code: "market.rule.828", floor_min: 2.8, ratio_max: 1.4e+01, seller_min: 1, penalty: 44 },
    MarketRule { code: "market.rule.829", floor_min: 2.9, ratio_max: 1.4e+01, seller_min: 2, penalty: 57 },
    MarketRule { code: "market.rule.830", floor_min: 3.0, ratio_max: 1.4e+01, seller_min: 3, penalty: 70 },
    MarketRule { code: "market.rule.831", floor_min: 3.1, ratio_max: 1.4e+01, seller_min: 4, penalty: 3 },
    MarketRule { code: "market.rule.832", floor_min: 3.2, ratio_max: 1.4e+01, seller_min: 5, penalty: 16 },
    MarketRule { code: "market.rule.833", floor_min: 3.3, ratio_max: 1.5e+01, seller_min: 6, penalty: 29 },
    MarketRule { code: "market.rule.834", floor_min: 3.4, ratio_max: 1.5e+01, seller_min: 7, penalty: 42 },
    MarketRule { code: "market.rule.835", floor_min: 3.5, ratio_max: 1.5e+01, seller_min: 8, penalty: 55 },
    MarketRule { code: "market.rule.836", floor_min: 3.6, ratio_max: 1.5e+01, seller_min: 9, penalty: 68 },
    MarketRule { code: "market.rule.837", floor_min: 3.7, ratio_max: 1.5e+01, seller_min: 1, penalty: 1 },
    MarketRule { code: "market.rule.838", floor_min: 3.8, ratio_max: 1.6e+01, seller_min: 2, penalty: 14 },
    MarketRule { code: "market.rule.839", floor_min: 3.9, ratio_max: 1.6e+01, seller_min: 3, penalty: 27 },
    MarketRule { code: "market.rule.840", floor_min: 4.0, ratio_max: 2.0, seller_min: 4, penalty: 40 },
    MarketRule { code: "market.rule.841", floor_min: 4.1, ratio_max: 2.2, seller_min: 5, penalty: 53 },
    MarketRule { code: "market.rule.842", floor_min: 4.2, ratio_max: 2.4, seller_min: 6, penalty: 66 },
    MarketRule { code: "market.rule.843", floor_min: 4.3, ratio_max: 2.6, seller_min: 7, penalty: 79 },
    MarketRule { code: "market.rule.844", floor_min: 4.4, ratio_max: 2.8, seller_min: 8, penalty: 12 },
    MarketRule { code: "market.rule.845", floor_min: 4.5, ratio_max: 3.0, seller_min: 9, penalty: 25 },
    MarketRule { code: "market.rule.846", floor_min: 4.6, ratio_max: 3.2, seller_min: 1, penalty: 38 },
    MarketRule { code: "market.rule.847", floor_min: 4.7, ratio_max: 3.4, seller_min: 2, penalty: 51 },
    MarketRule { code: "market.rule.848", floor_min: 4.8, ratio_max: 3.6, seller_min: 3, penalty: 64 },
    MarketRule { code: "market.rule.849", floor_min: 4.9, ratio_max: 3.8, seller_min: 4, penalty: 77 },
    MarketRule { code: "market.rule.850", floor_min: 0.01, ratio_max: 4.0, seller_min: 5, penalty: 10 },
    MarketRule { code: "market.rule.851", floor_min: 0.11, ratio_max: 4.2, seller_min: 6, penalty: 23 },
    MarketRule { code: "market.rule.852", floor_min: 0.21, ratio_max: 4.4, seller_min: 7, penalty: 36 },
    MarketRule { code: "market.rule.853", floor_min: 0.31, ratio_max: 4.6, seller_min: 8, penalty: 49 },
    MarketRule { code: "market.rule.854", floor_min: 0.41, ratio_max: 4.8, seller_min: 9, penalty: 62 },
    MarketRule { code: "market.rule.855", floor_min: 0.51, ratio_max: 5.0, seller_min: 1, penalty: 75 },
    MarketRule { code: "market.rule.856", floor_min: 0.61, ratio_max: 5.2, seller_min: 2, penalty: 8 },
    MarketRule { code: "market.rule.857", floor_min: 0.71, ratio_max: 5.4, seller_min: 3, penalty: 21 },
    MarketRule { code: "market.rule.858", floor_min: 0.81, ratio_max: 5.6, seller_min: 4, penalty: 34 },
    MarketRule { code: "market.rule.859", floor_min: 0.91, ratio_max: 5.8, seller_min: 5, penalty: 47 },
    MarketRule { code: "market.rule.860", floor_min: 1.0, ratio_max: 6.0, seller_min: 6, penalty: 60 },
    MarketRule { code: "market.rule.861", floor_min: 1.1, ratio_max: 6.2, seller_min: 7, penalty: 73 },
    MarketRule { code: "market.rule.862", floor_min: 1.2, ratio_max: 6.4, seller_min: 8, penalty: 6 },
    MarketRule { code: "market.rule.863", floor_min: 1.3, ratio_max: 6.6, seller_min: 9, penalty: 19 },
    MarketRule { code: "market.rule.864", floor_min: 1.4, ratio_max: 6.8, seller_min: 1, penalty: 32 },
    MarketRule { code: "market.rule.865", floor_min: 1.5, ratio_max: 7.0, seller_min: 2, penalty: 45 },
    MarketRule { code: "market.rule.866", floor_min: 1.6, ratio_max: 7.2, seller_min: 3, penalty: 58 },
    MarketRule { code: "market.rule.867", floor_min: 1.7, ratio_max: 7.4, seller_min: 4, penalty: 71 },
    MarketRule { code: "market.rule.868", floor_min: 1.8, ratio_max: 7.6, seller_min: 5, penalty: 4 },
    MarketRule { code: "market.rule.869", floor_min: 1.9, ratio_max: 7.8, seller_min: 6, penalty: 17 },
    MarketRule { code: "market.rule.870", floor_min: 2.0, ratio_max: 8.0, seller_min: 7, penalty: 30 },
    MarketRule { code: "market.rule.871", floor_min: 2.1, ratio_max: 8.2, seller_min: 8, penalty: 43 },
    MarketRule { code: "market.rule.872", floor_min: 2.2, ratio_max: 8.4, seller_min: 9, penalty: 56 },
    MarketRule { code: "market.rule.873", floor_min: 2.3, ratio_max: 8.6, seller_min: 1, penalty: 69 },
    MarketRule { code: "market.rule.874", floor_min: 2.4, ratio_max: 8.8, seller_min: 2, penalty: 2 },
    MarketRule { code: "market.rule.875", floor_min: 2.5, ratio_max: 9.0, seller_min: 3, penalty: 15 },
    MarketRule { code: "market.rule.876", floor_min: 2.6, ratio_max: 9.2, seller_min: 4, penalty: 28 },
    MarketRule { code: "market.rule.877", floor_min: 2.7, ratio_max: 9.4, seller_min: 5, penalty: 41 },
    MarketRule { code: "market.rule.878", floor_min: 2.8, ratio_max: 9.6, seller_min: 6, penalty: 54 },
    MarketRule { code: "market.rule.879", floor_min: 2.9, ratio_max: 9.8, seller_min: 7, penalty: 67 },
    MarketRule { code: "market.rule.880", floor_min: 3.0, ratio_max: 1e+01, seller_min: 8, penalty: 0 },
    MarketRule { code: "market.rule.881", floor_min: 3.1, ratio_max: 1e+01, seller_min: 9, penalty: 13 },
    MarketRule { code: "market.rule.882", floor_min: 3.2, ratio_max: 1e+01, seller_min: 1, penalty: 26 },
    MarketRule { code: "market.rule.883", floor_min: 3.3, ratio_max: 1.1e+01, seller_min: 2, penalty: 39 },
    MarketRule { code: "market.rule.884", floor_min: 3.4, ratio_max: 1.1e+01, seller_min: 3, penalty: 52 },
    MarketRule { code: "market.rule.885", floor_min: 3.5, ratio_max: 1.1e+01, seller_min: 4, penalty: 65 },
    MarketRule { code: "market.rule.886", floor_min: 3.6, ratio_max: 1.1e+01, seller_min: 5, penalty: 78 },
    MarketRule { code: "market.rule.887", floor_min: 3.7, ratio_max: 1.1e+01, seller_min: 6, penalty: 11 },
    MarketRule { code: "market.rule.888", floor_min: 3.8, ratio_max: 1.2e+01, seller_min: 7, penalty: 24 },
    MarketRule { code: "market.rule.889", floor_min: 3.9, ratio_max: 1.2e+01, seller_min: 8, penalty: 37 },
    MarketRule { code: "market.rule.890", floor_min: 4.0, ratio_max: 1.2e+01, seller_min: 9, penalty: 50 },
    MarketRule { code: "market.rule.891", floor_min: 4.1, ratio_max: 1.2e+01, seller_min: 1, penalty: 63 },
    MarketRule { code: "market.rule.892", floor_min: 4.2, ratio_max: 1.2e+01, seller_min: 2, penalty: 76 },
    MarketRule { code: "market.rule.893", floor_min: 4.3, ratio_max: 1.3e+01, seller_min: 3, penalty: 9 },
    MarketRule { code: "market.rule.894", floor_min: 4.4, ratio_max: 1.3e+01, seller_min: 4, penalty: 22 },
    MarketRule { code: "market.rule.895", floor_min: 4.5, ratio_max: 1.3e+01, seller_min: 5, penalty: 35 },
    MarketRule { code: "market.rule.896", floor_min: 4.6, ratio_max: 1.3e+01, seller_min: 6, penalty: 48 },
    MarketRule { code: "market.rule.897", floor_min: 4.7, ratio_max: 1.3e+01, seller_min: 7, penalty: 61 },
    MarketRule { code: "market.rule.898", floor_min: 4.8, ratio_max: 1.4e+01, seller_min: 8, penalty: 74 },
    MarketRule { code: "market.rule.899", floor_min: 4.9, ratio_max: 1.4e+01, seller_min: 9, penalty: 7 },
] }
pub fn evaluate_market_catalog(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let mut score = 0u32;
    for rule in market_rule_catalog() {
        if a.floor_price.as_f64() >= rule.floor_min && a.max_price_to_floor_ratio <= rule.ratio_max && a.unique_seller_count >= rule.seller_min {
            score = score.saturating_add(rule.penalty);
        }
    }
    score.saturating_add(bundle.items.len() as u32).min(20_000)
}
pub fn evaluate_market_rule_000(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 1;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.0;
    if enough_items && seller_ok && ratio_ok { 0 } else { 0 }
}
pub fn evaluate_market_rule_001(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 2;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.2;
    if enough_items && seller_ok && ratio_ok { 13 } else { 0 }
}
pub fn evaluate_market_rule_002(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 3;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.4;
    if enough_items && seller_ok && ratio_ok { 26 } else { 0 }
}
pub fn evaluate_market_rule_003(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 4;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.6;
    if enough_items && seller_ok && ratio_ok { 39 } else { 0 }
}
pub fn evaluate_market_rule_004(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 5;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.8;
    if enough_items && seller_ok && ratio_ok { 52 } else { 0 }
}
pub fn evaluate_market_rule_005(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 6;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.0;
    if enough_items && seller_ok && ratio_ok { 65 } else { 0 }
}
pub fn evaluate_market_rule_006(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 7;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.2;
    if enough_items && seller_ok && ratio_ok { 78 } else { 0 }
}
pub fn evaluate_market_rule_007(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 8;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.4;
    if enough_items && seller_ok && ratio_ok { 11 } else { 0 }
}
pub fn evaluate_market_rule_008(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 9;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.6;
    if enough_items && seller_ok && ratio_ok { 24 } else { 0 }
}
pub fn evaluate_market_rule_009(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 10;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.8;
    if enough_items && seller_ok && ratio_ok { 37 } else { 0 }
}
pub fn evaluate_market_rule_010(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 11;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.0;
    if enough_items && seller_ok && ratio_ok { 50 } else { 0 }
}
pub fn evaluate_market_rule_011(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 12;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.2;
    if enough_items && seller_ok && ratio_ok { 63 } else { 0 }
}
pub fn evaluate_market_rule_012(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 13;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.4;
    if enough_items && seller_ok && ratio_ok { 76 } else { 0 }
}
pub fn evaluate_market_rule_013(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 14;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.6;
    if enough_items && seller_ok && ratio_ok { 9 } else { 0 }
}
pub fn evaluate_market_rule_014(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 15;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.8;
    if enough_items && seller_ok && ratio_ok { 22 } else { 0 }
}
pub fn evaluate_market_rule_015(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 16;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.0;
    if enough_items && seller_ok && ratio_ok { 35 } else { 0 }
}
pub fn evaluate_market_rule_016(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 17;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.2;
    if enough_items && seller_ok && ratio_ok { 48 } else { 0 }
}
pub fn evaluate_market_rule_017(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 18;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.4;
    if enough_items && seller_ok && ratio_ok { 61 } else { 0 }
}
pub fn evaluate_market_rule_018(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 19;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.6;
    if enough_items && seller_ok && ratio_ok { 74 } else { 0 }
}
pub fn evaluate_market_rule_019(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 20;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.8;
    if enough_items && seller_ok && ratio_ok { 7 } else { 0 }
}
pub fn evaluate_market_rule_020(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 1;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.0;
    if enough_items && seller_ok && ratio_ok { 20 } else { 0 }
}
pub fn evaluate_market_rule_021(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 2;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.2;
    if enough_items && seller_ok && ratio_ok { 33 } else { 0 }
}
pub fn evaluate_market_rule_022(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 3;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.4;
    if enough_items && seller_ok && ratio_ok { 46 } else { 0 }
}
pub fn evaluate_market_rule_023(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 4;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.6;
    if enough_items && seller_ok && ratio_ok { 59 } else { 0 }
}
pub fn evaluate_market_rule_024(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 5;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.8;
    if enough_items && seller_ok && ratio_ok { 72 } else { 0 }
}
pub fn evaluate_market_rule_025(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 6;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.0;
    if enough_items && seller_ok && ratio_ok { 5 } else { 0 }
}
pub fn evaluate_market_rule_026(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 7;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.2;
    if enough_items && seller_ok && ratio_ok { 18 } else { 0 }
}
pub fn evaluate_market_rule_027(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 8;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.4;
    if enough_items && seller_ok && ratio_ok { 31 } else { 0 }
}
pub fn evaluate_market_rule_028(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 9;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.6;
    if enough_items && seller_ok && ratio_ok { 44 } else { 0 }
}
pub fn evaluate_market_rule_029(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 10;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.8;
    if enough_items && seller_ok && ratio_ok { 57 } else { 0 }
}
pub fn evaluate_market_rule_030(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 11;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.0;
    if enough_items && seller_ok && ratio_ok { 70 } else { 0 }
}
pub fn evaluate_market_rule_031(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 12;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.2;
    if enough_items && seller_ok && ratio_ok { 3 } else { 0 }
}
pub fn evaluate_market_rule_032(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 13;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.4;
    if enough_items && seller_ok && ratio_ok { 16 } else { 0 }
}
pub fn evaluate_market_rule_033(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 14;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.6;
    if enough_items && seller_ok && ratio_ok { 29 } else { 0 }
}
pub fn evaluate_market_rule_034(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 15;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.8;
    if enough_items && seller_ok && ratio_ok { 42 } else { 0 }
}
pub fn evaluate_market_rule_035(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 16;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.0;
    if enough_items && seller_ok && ratio_ok { 55 } else { 0 }
}
pub fn evaluate_market_rule_036(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 17;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.2;
    if enough_items && seller_ok && ratio_ok { 68 } else { 0 }
}
pub fn evaluate_market_rule_037(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 18;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.4;
    if enough_items && seller_ok && ratio_ok { 1 } else { 0 }
}
pub fn evaluate_market_rule_038(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 19;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.6;
    if enough_items && seller_ok && ratio_ok { 14 } else { 0 }
}
pub fn evaluate_market_rule_039(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 20;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.8;
    if enough_items && seller_ok && ratio_ok { 27 } else { 0 }
}
pub fn evaluate_market_rule_040(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 1;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 1e+01;
    if enough_items && seller_ok && ratio_ok { 40 } else { 0 }
}
pub fn evaluate_market_rule_041(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 2;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 1e+01;
    if enough_items && seller_ok && ratio_ok { 53 } else { 0 }
}
pub fn evaluate_market_rule_042(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 3;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 1e+01;
    if enough_items && seller_ok && ratio_ok { 66 } else { 0 }
}
pub fn evaluate_market_rule_043(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 4;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 79 } else { 0 }
}
pub fn evaluate_market_rule_044(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 5;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 12 } else { 0 }
}
pub fn evaluate_market_rule_045(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 6;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 25 } else { 0 }
}
pub fn evaluate_market_rule_046(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 7;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 38 } else { 0 }
}
pub fn evaluate_market_rule_047(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 8;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 51 } else { 0 }
}
pub fn evaluate_market_rule_048(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 9;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 64 } else { 0 }
}
pub fn evaluate_market_rule_049(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 10;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 77 } else { 0 }
}
pub fn evaluate_market_rule_050(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 11;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 10 } else { 0 }
}
pub fn evaluate_market_rule_051(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 12;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 23 } else { 0 }
}
pub fn evaluate_market_rule_052(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 13;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 36 } else { 0 }
}
pub fn evaluate_market_rule_053(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 14;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 49 } else { 0 }
}
pub fn evaluate_market_rule_054(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 15;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 62 } else { 0 }
}
pub fn evaluate_market_rule_055(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 16;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 75 } else { 0 }
}
pub fn evaluate_market_rule_056(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 17;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 8 } else { 0 }
}
pub fn evaluate_market_rule_057(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 18;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 21 } else { 0 }
}
pub fn evaluate_market_rule_058(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 19;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 34 } else { 0 }
}
pub fn evaluate_market_rule_059(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 20;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 47 } else { 0 }
}
pub fn evaluate_market_rule_060(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 1;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 60 } else { 0 }
}
pub fn evaluate_market_rule_061(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 2;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 73 } else { 0 }
}
pub fn evaluate_market_rule_062(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 3;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 6 } else { 0 }
}
pub fn evaluate_market_rule_063(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 4;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 19 } else { 0 }
}
pub fn evaluate_market_rule_064(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 5;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 32 } else { 0 }
}
pub fn evaluate_market_rule_065(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 6;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 45 } else { 0 }
}
pub fn evaluate_market_rule_066(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 7;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 58 } else { 0 }
}
pub fn evaluate_market_rule_067(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 8;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 71 } else { 0 }
}
pub fn evaluate_market_rule_068(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 9;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.6e+01;
    if enough_items && seller_ok && ratio_ok { 4 } else { 0 }
}
pub fn evaluate_market_rule_069(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 10;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.6e+01;
    if enough_items && seller_ok && ratio_ok { 17 } else { 0 }
}
pub fn evaluate_market_rule_070(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 11;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.0;
    if enough_items && seller_ok && ratio_ok { 30 } else { 0 }
}
pub fn evaluate_market_rule_071(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 12;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.2;
    if enough_items && seller_ok && ratio_ok { 43 } else { 0 }
}
pub fn evaluate_market_rule_072(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 13;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.4;
    if enough_items && seller_ok && ratio_ok { 56 } else { 0 }
}
pub fn evaluate_market_rule_073(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 14;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.6;
    if enough_items && seller_ok && ratio_ok { 69 } else { 0 }
}
pub fn evaluate_market_rule_074(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 15;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.8;
    if enough_items && seller_ok && ratio_ok { 2 } else { 0 }
}
pub fn evaluate_market_rule_075(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 16;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.0;
    if enough_items && seller_ok && ratio_ok { 15 } else { 0 }
}
pub fn evaluate_market_rule_076(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 17;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.2;
    if enough_items && seller_ok && ratio_ok { 28 } else { 0 }
}
pub fn evaluate_market_rule_077(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 18;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.4;
    if enough_items && seller_ok && ratio_ok { 41 } else { 0 }
}
pub fn evaluate_market_rule_078(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 19;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.6;
    if enough_items && seller_ok && ratio_ok { 54 } else { 0 }
}
pub fn evaluate_market_rule_079(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 20;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.8;
    if enough_items && seller_ok && ratio_ok { 67 } else { 0 }
}
pub fn evaluate_market_rule_080(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 1;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.0;
    if enough_items && seller_ok && ratio_ok { 0 } else { 0 }
}
pub fn evaluate_market_rule_081(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 2;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.2;
    if enough_items && seller_ok && ratio_ok { 13 } else { 0 }
}
pub fn evaluate_market_rule_082(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 3;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.4;
    if enough_items && seller_ok && ratio_ok { 26 } else { 0 }
}
pub fn evaluate_market_rule_083(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 4;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.6;
    if enough_items && seller_ok && ratio_ok { 39 } else { 0 }
}
pub fn evaluate_market_rule_084(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 5;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.8;
    if enough_items && seller_ok && ratio_ok { 52 } else { 0 }
}
pub fn evaluate_market_rule_085(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 6;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.0;
    if enough_items && seller_ok && ratio_ok { 65 } else { 0 }
}
pub fn evaluate_market_rule_086(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 7;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.2;
    if enough_items && seller_ok && ratio_ok { 78 } else { 0 }
}
pub fn evaluate_market_rule_087(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 8;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.4;
    if enough_items && seller_ok && ratio_ok { 11 } else { 0 }
}
pub fn evaluate_market_rule_088(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 9;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.6;
    if enough_items && seller_ok && ratio_ok { 24 } else { 0 }
}
pub fn evaluate_market_rule_089(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 10;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.8;
    if enough_items && seller_ok && ratio_ok { 37 } else { 0 }
}
pub fn evaluate_market_rule_090(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 11;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.0;
    if enough_items && seller_ok && ratio_ok { 50 } else { 0 }
}
pub fn evaluate_market_rule_091(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 12;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.2;
    if enough_items && seller_ok && ratio_ok { 63 } else { 0 }
}
pub fn evaluate_market_rule_092(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 13;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.4;
    if enough_items && seller_ok && ratio_ok { 76 } else { 0 }
}
pub fn evaluate_market_rule_093(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 14;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.6;
    if enough_items && seller_ok && ratio_ok { 9 } else { 0 }
}
pub fn evaluate_market_rule_094(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 15;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.8;
    if enough_items && seller_ok && ratio_ok { 22 } else { 0 }
}
pub fn evaluate_market_rule_095(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 16;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.0;
    if enough_items && seller_ok && ratio_ok { 35 } else { 0 }
}
pub fn evaluate_market_rule_096(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 17;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.2;
    if enough_items && seller_ok && ratio_ok { 48 } else { 0 }
}
pub fn evaluate_market_rule_097(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 18;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.4;
    if enough_items && seller_ok && ratio_ok { 61 } else { 0 }
}
pub fn evaluate_market_rule_098(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 19;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.6;
    if enough_items && seller_ok && ratio_ok { 74 } else { 0 }
}
pub fn evaluate_market_rule_099(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 20;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.8;
    if enough_items && seller_ok && ratio_ok { 7 } else { 0 }
}
pub fn evaluate_market_rule_100(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 1;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.0;
    if enough_items && seller_ok && ratio_ok { 20 } else { 0 }
}
pub fn evaluate_market_rule_101(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 2;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.2;
    if enough_items && seller_ok && ratio_ok { 33 } else { 0 }
}
pub fn evaluate_market_rule_102(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 3;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.4;
    if enough_items && seller_ok && ratio_ok { 46 } else { 0 }
}
pub fn evaluate_market_rule_103(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 4;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.6;
    if enough_items && seller_ok && ratio_ok { 59 } else { 0 }
}
pub fn evaluate_market_rule_104(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 5;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.8;
    if enough_items && seller_ok && ratio_ok { 72 } else { 0 }
}
pub fn evaluate_market_rule_105(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 6;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.0;
    if enough_items && seller_ok && ratio_ok { 5 } else { 0 }
}
pub fn evaluate_market_rule_106(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 7;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.2;
    if enough_items && seller_ok && ratio_ok { 18 } else { 0 }
}
pub fn evaluate_market_rule_107(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 8;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.4;
    if enough_items && seller_ok && ratio_ok { 31 } else { 0 }
}
pub fn evaluate_market_rule_108(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 9;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.6;
    if enough_items && seller_ok && ratio_ok { 44 } else { 0 }
}
pub fn evaluate_market_rule_109(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 10;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.8;
    if enough_items && seller_ok && ratio_ok { 57 } else { 0 }
}
pub fn evaluate_market_rule_110(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 11;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 1e+01;
    if enough_items && seller_ok && ratio_ok { 70 } else { 0 }
}
pub fn evaluate_market_rule_111(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 12;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 1e+01;
    if enough_items && seller_ok && ratio_ok { 3 } else { 0 }
}
pub fn evaluate_market_rule_112(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 13;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 1e+01;
    if enough_items && seller_ok && ratio_ok { 16 } else { 0 }
}
pub fn evaluate_market_rule_113(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 14;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 29 } else { 0 }
}
pub fn evaluate_market_rule_114(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 15;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 42 } else { 0 }
}
pub fn evaluate_market_rule_115(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 16;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 55 } else { 0 }
}
pub fn evaluate_market_rule_116(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 17;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 68 } else { 0 }
}
pub fn evaluate_market_rule_117(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 18;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 1 } else { 0 }
}
pub fn evaluate_market_rule_118(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 19;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 14 } else { 0 }
}
pub fn evaluate_market_rule_119(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 20;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 27 } else { 0 }
}
pub fn evaluate_market_rule_120(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 1;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 40 } else { 0 }
}
pub fn evaluate_market_rule_121(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 2;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 53 } else { 0 }
}
pub fn evaluate_market_rule_122(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 3;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 66 } else { 0 }
}
pub fn evaluate_market_rule_123(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 4;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 79 } else { 0 }
}
pub fn evaluate_market_rule_124(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 5;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 12 } else { 0 }
}
pub fn evaluate_market_rule_125(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 6;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 25 } else { 0 }
}
pub fn evaluate_market_rule_126(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 7;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 38 } else { 0 }
}
pub fn evaluate_market_rule_127(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 8;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 51 } else { 0 }
}
pub fn evaluate_market_rule_128(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 9;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 64 } else { 0 }
}
pub fn evaluate_market_rule_129(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 10;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 77 } else { 0 }
}
pub fn evaluate_market_rule_130(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 11;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 10 } else { 0 }
}
pub fn evaluate_market_rule_131(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 12;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 23 } else { 0 }
}
pub fn evaluate_market_rule_132(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 13;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 36 } else { 0 }
}
pub fn evaluate_market_rule_133(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 14;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 49 } else { 0 }
}
pub fn evaluate_market_rule_134(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 15;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 62 } else { 0 }
}
pub fn evaluate_market_rule_135(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 16;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 75 } else { 0 }
}
pub fn evaluate_market_rule_136(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 17;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 8 } else { 0 }
}
pub fn evaluate_market_rule_137(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 18;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 21 } else { 0 }
}
pub fn evaluate_market_rule_138(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 19;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.6e+01;
    if enough_items && seller_ok && ratio_ok { 34 } else { 0 }
}
pub fn evaluate_market_rule_139(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 20;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.6e+01;
    if enough_items && seller_ok && ratio_ok { 47 } else { 0 }
}
pub fn evaluate_market_rule_140(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 1;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.0;
    if enough_items && seller_ok && ratio_ok { 60 } else { 0 }
}
pub fn evaluate_market_rule_141(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 2;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.2;
    if enough_items && seller_ok && ratio_ok { 73 } else { 0 }
}
pub fn evaluate_market_rule_142(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 3;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.4;
    if enough_items && seller_ok && ratio_ok { 6 } else { 0 }
}
pub fn evaluate_market_rule_143(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 4;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.6;
    if enough_items && seller_ok && ratio_ok { 19 } else { 0 }
}
pub fn evaluate_market_rule_144(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 5;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.8;
    if enough_items && seller_ok && ratio_ok { 32 } else { 0 }
}
pub fn evaluate_market_rule_145(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 6;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.0;
    if enough_items && seller_ok && ratio_ok { 45 } else { 0 }
}
pub fn evaluate_market_rule_146(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 7;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.2;
    if enough_items && seller_ok && ratio_ok { 58 } else { 0 }
}
pub fn evaluate_market_rule_147(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 8;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.4;
    if enough_items && seller_ok && ratio_ok { 71 } else { 0 }
}
pub fn evaluate_market_rule_148(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 9;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.6;
    if enough_items && seller_ok && ratio_ok { 4 } else { 0 }
}
pub fn evaluate_market_rule_149(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 10;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.8;
    if enough_items && seller_ok && ratio_ok { 17 } else { 0 }
}
pub fn evaluate_market_rule_150(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 11;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.0;
    if enough_items && seller_ok && ratio_ok { 30 } else { 0 }
}
pub fn evaluate_market_rule_151(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 12;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.2;
    if enough_items && seller_ok && ratio_ok { 43 } else { 0 }
}
pub fn evaluate_market_rule_152(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 13;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.4;
    if enough_items && seller_ok && ratio_ok { 56 } else { 0 }
}
pub fn evaluate_market_rule_153(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 14;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.6;
    if enough_items && seller_ok && ratio_ok { 69 } else { 0 }
}
pub fn evaluate_market_rule_154(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 15;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.8;
    if enough_items && seller_ok && ratio_ok { 2 } else { 0 }
}
pub fn evaluate_market_rule_155(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 16;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.0;
    if enough_items && seller_ok && ratio_ok { 15 } else { 0 }
}
pub fn evaluate_market_rule_156(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 17;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.2;
    if enough_items && seller_ok && ratio_ok { 28 } else { 0 }
}
pub fn evaluate_market_rule_157(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 18;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.4;
    if enough_items && seller_ok && ratio_ok { 41 } else { 0 }
}
pub fn evaluate_market_rule_158(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 19;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.6;
    if enough_items && seller_ok && ratio_ok { 54 } else { 0 }
}
pub fn evaluate_market_rule_159(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 20;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.8;
    if enough_items && seller_ok && ratio_ok { 67 } else { 0 }
}
pub fn evaluate_market_rule_160(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 1;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.0;
    if enough_items && seller_ok && ratio_ok { 0 } else { 0 }
}
pub fn evaluate_market_rule_161(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 2;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.2;
    if enough_items && seller_ok && ratio_ok { 13 } else { 0 }
}
pub fn evaluate_market_rule_162(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 3;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.4;
    if enough_items && seller_ok && ratio_ok { 26 } else { 0 }
}
pub fn evaluate_market_rule_163(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 4;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.6;
    if enough_items && seller_ok && ratio_ok { 39 } else { 0 }
}
pub fn evaluate_market_rule_164(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 5;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.8;
    if enough_items && seller_ok && ratio_ok { 52 } else { 0 }
}
pub fn evaluate_market_rule_165(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 6;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.0;
    if enough_items && seller_ok && ratio_ok { 65 } else { 0 }
}
pub fn evaluate_market_rule_166(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 7;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.2;
    if enough_items && seller_ok && ratio_ok { 78 } else { 0 }
}
pub fn evaluate_market_rule_167(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 8;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.4;
    if enough_items && seller_ok && ratio_ok { 11 } else { 0 }
}
pub fn evaluate_market_rule_168(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 9;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.6;
    if enough_items && seller_ok && ratio_ok { 24 } else { 0 }
}
pub fn evaluate_market_rule_169(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 10;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.8;
    if enough_items && seller_ok && ratio_ok { 37 } else { 0 }
}
pub fn evaluate_market_rule_170(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 11;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.0;
    if enough_items && seller_ok && ratio_ok { 50 } else { 0 }
}
pub fn evaluate_market_rule_171(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 12;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.2;
    if enough_items && seller_ok && ratio_ok { 63 } else { 0 }
}
pub fn evaluate_market_rule_172(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 13;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.4;
    if enough_items && seller_ok && ratio_ok { 76 } else { 0 }
}
pub fn evaluate_market_rule_173(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 14;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.6;
    if enough_items && seller_ok && ratio_ok { 9 } else { 0 }
}
pub fn evaluate_market_rule_174(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 15;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.8;
    if enough_items && seller_ok && ratio_ok { 22 } else { 0 }
}
pub fn evaluate_market_rule_175(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 16;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.0;
    if enough_items && seller_ok && ratio_ok { 35 } else { 0 }
}
pub fn evaluate_market_rule_176(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 17;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.2;
    if enough_items && seller_ok && ratio_ok { 48 } else { 0 }
}
pub fn evaluate_market_rule_177(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 18;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.4;
    if enough_items && seller_ok && ratio_ok { 61 } else { 0 }
}
pub fn evaluate_market_rule_178(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 19;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.6;
    if enough_items && seller_ok && ratio_ok { 74 } else { 0 }
}
pub fn evaluate_market_rule_179(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 20;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.8;
    if enough_items && seller_ok && ratio_ok { 7 } else { 0 }
}
pub fn evaluate_market_rule_180(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 1;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 1e+01;
    if enough_items && seller_ok && ratio_ok { 20 } else { 0 }
}
pub fn evaluate_market_rule_181(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 2;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 1e+01;
    if enough_items && seller_ok && ratio_ok { 33 } else { 0 }
}
pub fn evaluate_market_rule_182(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 3;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 1e+01;
    if enough_items && seller_ok && ratio_ok { 46 } else { 0 }
}
pub fn evaluate_market_rule_183(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 4;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 59 } else { 0 }
}
pub fn evaluate_market_rule_184(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 5;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 72 } else { 0 }
}
pub fn evaluate_market_rule_185(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 6;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 5 } else { 0 }
}
pub fn evaluate_market_rule_186(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 7;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 18 } else { 0 }
}
pub fn evaluate_market_rule_187(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 8;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 31 } else { 0 }
}
pub fn evaluate_market_rule_188(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 9;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 44 } else { 0 }
}
pub fn evaluate_market_rule_189(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 10;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 57 } else { 0 }
}
pub fn evaluate_market_rule_190(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 11;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 70 } else { 0 }
}
pub fn evaluate_market_rule_191(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 12;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 3 } else { 0 }
}
pub fn evaluate_market_rule_192(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 13;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 16 } else { 0 }
}
pub fn evaluate_market_rule_193(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 14;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 29 } else { 0 }
}
pub fn evaluate_market_rule_194(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 15;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 42 } else { 0 }
}
pub fn evaluate_market_rule_195(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 16;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 55 } else { 0 }
}
pub fn evaluate_market_rule_196(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 17;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 68 } else { 0 }
}
pub fn evaluate_market_rule_197(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 18;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 1 } else { 0 }
}
pub fn evaluate_market_rule_198(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 19;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 14 } else { 0 }
}
pub fn evaluate_market_rule_199(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 20;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 27 } else { 0 }
}
pub fn evaluate_market_rule_200(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 1;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 40 } else { 0 }
}
pub fn evaluate_market_rule_201(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 2;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 53 } else { 0 }
}
pub fn evaluate_market_rule_202(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 3;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 66 } else { 0 }
}
pub fn evaluate_market_rule_203(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 4;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 79 } else { 0 }
}
pub fn evaluate_market_rule_204(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 5;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 12 } else { 0 }
}
pub fn evaluate_market_rule_205(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 6;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 25 } else { 0 }
}
pub fn evaluate_market_rule_206(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 7;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 38 } else { 0 }
}
pub fn evaluate_market_rule_207(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 8;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 51 } else { 0 }
}
pub fn evaluate_market_rule_208(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 9;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.6e+01;
    if enough_items && seller_ok && ratio_ok { 64 } else { 0 }
}
pub fn evaluate_market_rule_209(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 10;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.6e+01;
    if enough_items && seller_ok && ratio_ok { 77 } else { 0 }
}
pub fn evaluate_market_rule_210(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 11;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.0;
    if enough_items && seller_ok && ratio_ok { 10 } else { 0 }
}
pub fn evaluate_market_rule_211(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 12;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.2;
    if enough_items && seller_ok && ratio_ok { 23 } else { 0 }
}
pub fn evaluate_market_rule_212(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 13;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.4;
    if enough_items && seller_ok && ratio_ok { 36 } else { 0 }
}
pub fn evaluate_market_rule_213(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 14;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.6;
    if enough_items && seller_ok && ratio_ok { 49 } else { 0 }
}
pub fn evaluate_market_rule_214(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 15;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.8;
    if enough_items && seller_ok && ratio_ok { 62 } else { 0 }
}
pub fn evaluate_market_rule_215(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 16;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.0;
    if enough_items && seller_ok && ratio_ok { 75 } else { 0 }
}
pub fn evaluate_market_rule_216(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 17;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.2;
    if enough_items && seller_ok && ratio_ok { 8 } else { 0 }
}
pub fn evaluate_market_rule_217(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 18;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.4;
    if enough_items && seller_ok && ratio_ok { 21 } else { 0 }
}
pub fn evaluate_market_rule_218(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 19;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.6;
    if enough_items && seller_ok && ratio_ok { 34 } else { 0 }
}
pub fn evaluate_market_rule_219(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 20;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.8;
    if enough_items && seller_ok && ratio_ok { 47 } else { 0 }
}
pub fn evaluate_market_rule_220(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 1;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.0;
    if enough_items && seller_ok && ratio_ok { 60 } else { 0 }
}
pub fn evaluate_market_rule_221(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 2;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.2;
    if enough_items && seller_ok && ratio_ok { 73 } else { 0 }
}
pub fn evaluate_market_rule_222(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 3;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.4;
    if enough_items && seller_ok && ratio_ok { 6 } else { 0 }
}
pub fn evaluate_market_rule_223(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 4;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.6;
    if enough_items && seller_ok && ratio_ok { 19 } else { 0 }
}
pub fn evaluate_market_rule_224(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 5;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.8;
    if enough_items && seller_ok && ratio_ok { 32 } else { 0 }
}
pub fn evaluate_market_rule_225(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 6;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.0;
    if enough_items && seller_ok && ratio_ok { 45 } else { 0 }
}
pub fn evaluate_market_rule_226(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 7;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.2;
    if enough_items && seller_ok && ratio_ok { 58 } else { 0 }
}
pub fn evaluate_market_rule_227(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 8;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.4;
    if enough_items && seller_ok && ratio_ok { 71 } else { 0 }
}
pub fn evaluate_market_rule_228(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 9;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.6;
    if enough_items && seller_ok && ratio_ok { 4 } else { 0 }
}
pub fn evaluate_market_rule_229(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 10;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.8;
    if enough_items && seller_ok && ratio_ok { 17 } else { 0 }
}
pub fn evaluate_market_rule_230(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 11;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.0;
    if enough_items && seller_ok && ratio_ok { 30 } else { 0 }
}
pub fn evaluate_market_rule_231(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 12;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.2;
    if enough_items && seller_ok && ratio_ok { 43 } else { 0 }
}
pub fn evaluate_market_rule_232(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 13;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.4;
    if enough_items && seller_ok && ratio_ok { 56 } else { 0 }
}
pub fn evaluate_market_rule_233(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 14;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.6;
    if enough_items && seller_ok && ratio_ok { 69 } else { 0 }
}
pub fn evaluate_market_rule_234(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 15;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.8;
    if enough_items && seller_ok && ratio_ok { 2 } else { 0 }
}
pub fn evaluate_market_rule_235(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 16;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.0;
    if enough_items && seller_ok && ratio_ok { 15 } else { 0 }
}
pub fn evaluate_market_rule_236(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 17;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.2;
    if enough_items && seller_ok && ratio_ok { 28 } else { 0 }
}
pub fn evaluate_market_rule_237(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 18;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.4;
    if enough_items && seller_ok && ratio_ok { 41 } else { 0 }
}
pub fn evaluate_market_rule_238(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 19;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.6;
    if enough_items && seller_ok && ratio_ok { 54 } else { 0 }
}
pub fn evaluate_market_rule_239(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 20;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.8;
    if enough_items && seller_ok && ratio_ok { 67 } else { 0 }
}
pub fn evaluate_market_rule_240(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 1;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.0;
    if enough_items && seller_ok && ratio_ok { 0 } else { 0 }
}
pub fn evaluate_market_rule_241(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 2;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.2;
    if enough_items && seller_ok && ratio_ok { 13 } else { 0 }
}
pub fn evaluate_market_rule_242(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 3;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.4;
    if enough_items && seller_ok && ratio_ok { 26 } else { 0 }
}
pub fn evaluate_market_rule_243(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 4;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.6;
    if enough_items && seller_ok && ratio_ok { 39 } else { 0 }
}
pub fn evaluate_market_rule_244(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 5;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.8;
    if enough_items && seller_ok && ratio_ok { 52 } else { 0 }
}
pub fn evaluate_market_rule_245(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 6;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.0;
    if enough_items && seller_ok && ratio_ok { 65 } else { 0 }
}
pub fn evaluate_market_rule_246(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 7;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.2;
    if enough_items && seller_ok && ratio_ok { 78 } else { 0 }
}
pub fn evaluate_market_rule_247(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 8;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.4;
    if enough_items && seller_ok && ratio_ok { 11 } else { 0 }
}
pub fn evaluate_market_rule_248(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 9;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.6;
    if enough_items && seller_ok && ratio_ok { 24 } else { 0 }
}
pub fn evaluate_market_rule_249(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 10;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.8;
    if enough_items && seller_ok && ratio_ok { 37 } else { 0 }
}
pub fn evaluate_market_rule_250(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 11;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 1e+01;
    if enough_items && seller_ok && ratio_ok { 50 } else { 0 }
}
pub fn evaluate_market_rule_251(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 12;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 1e+01;
    if enough_items && seller_ok && ratio_ok { 63 } else { 0 }
}
pub fn evaluate_market_rule_252(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 13;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 1e+01;
    if enough_items && seller_ok && ratio_ok { 76 } else { 0 }
}
pub fn evaluate_market_rule_253(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 14;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 9 } else { 0 }
}
pub fn evaluate_market_rule_254(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 15;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 22 } else { 0 }
}
pub fn evaluate_market_rule_255(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 16;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 35 } else { 0 }
}
pub fn evaluate_market_rule_256(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 17;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 48 } else { 0 }
}
pub fn evaluate_market_rule_257(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 18;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 61 } else { 0 }
}
pub fn evaluate_market_rule_258(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 19;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 74 } else { 0 }
}
pub fn evaluate_market_rule_259(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 20;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 7 } else { 0 }
}
pub fn evaluate_market_rule_260(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 1;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 20 } else { 0 }
}
pub fn evaluate_market_rule_261(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 2;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 33 } else { 0 }
}
pub fn evaluate_market_rule_262(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 3;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 46 } else { 0 }
}
pub fn evaluate_market_rule_263(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 4;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 59 } else { 0 }
}
pub fn evaluate_market_rule_264(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 5;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 72 } else { 0 }
}
pub fn evaluate_market_rule_265(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 6;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 5 } else { 0 }
}
pub fn evaluate_market_rule_266(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 7;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 18 } else { 0 }
}
pub fn evaluate_market_rule_267(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 8;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 31 } else { 0 }
}
pub fn evaluate_market_rule_268(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 9;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 44 } else { 0 }
}
pub fn evaluate_market_rule_269(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 10;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 57 } else { 0 }
}
pub fn evaluate_market_rule_270(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 11;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 70 } else { 0 }
}
pub fn evaluate_market_rule_271(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 12;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 3 } else { 0 }
}
pub fn evaluate_market_rule_272(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 13;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 16 } else { 0 }
}
pub fn evaluate_market_rule_273(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 14;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 29 } else { 0 }
}
pub fn evaluate_market_rule_274(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 15;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 42 } else { 0 }
}
pub fn evaluate_market_rule_275(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 16;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 55 } else { 0 }
}
pub fn evaluate_market_rule_276(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 17;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 68 } else { 0 }
}
pub fn evaluate_market_rule_277(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 18;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 1 } else { 0 }
}
pub fn evaluate_market_rule_278(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 19;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.6e+01;
    if enough_items && seller_ok && ratio_ok { 14 } else { 0 }
}
pub fn evaluate_market_rule_279(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 20;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.6e+01;
    if enough_items && seller_ok && ratio_ok { 27 } else { 0 }
}
pub fn evaluate_market_rule_280(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 1;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.0;
    if enough_items && seller_ok && ratio_ok { 40 } else { 0 }
}
pub fn evaluate_market_rule_281(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 2;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.2;
    if enough_items && seller_ok && ratio_ok { 53 } else { 0 }
}
pub fn evaluate_market_rule_282(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 3;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.4;
    if enough_items && seller_ok && ratio_ok { 66 } else { 0 }
}
pub fn evaluate_market_rule_283(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 4;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.6;
    if enough_items && seller_ok && ratio_ok { 79 } else { 0 }
}
pub fn evaluate_market_rule_284(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 5;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.8;
    if enough_items && seller_ok && ratio_ok { 12 } else { 0 }
}
pub fn evaluate_market_rule_285(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 6;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.0;
    if enough_items && seller_ok && ratio_ok { 25 } else { 0 }
}
pub fn evaluate_market_rule_286(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 7;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.2;
    if enough_items && seller_ok && ratio_ok { 38 } else { 0 }
}
pub fn evaluate_market_rule_287(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 8;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.4;
    if enough_items && seller_ok && ratio_ok { 51 } else { 0 }
}
pub fn evaluate_market_rule_288(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 9;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.6;
    if enough_items && seller_ok && ratio_ok { 64 } else { 0 }
}
pub fn evaluate_market_rule_289(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 10;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.8;
    if enough_items && seller_ok && ratio_ok { 77 } else { 0 }
}
pub fn evaluate_market_rule_290(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 11;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.0;
    if enough_items && seller_ok && ratio_ok { 10 } else { 0 }
}
pub fn evaluate_market_rule_291(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 12;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.2;
    if enough_items && seller_ok && ratio_ok { 23 } else { 0 }
}
pub fn evaluate_market_rule_292(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 13;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.4;
    if enough_items && seller_ok && ratio_ok { 36 } else { 0 }
}
pub fn evaluate_market_rule_293(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 14;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.6;
    if enough_items && seller_ok && ratio_ok { 49 } else { 0 }
}
pub fn evaluate_market_rule_294(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 15;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.8;
    if enough_items && seller_ok && ratio_ok { 62 } else { 0 }
}
pub fn evaluate_market_rule_295(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 16;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.0;
    if enough_items && seller_ok && ratio_ok { 75 } else { 0 }
}
pub fn evaluate_market_rule_296(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 17;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.2;
    if enough_items && seller_ok && ratio_ok { 8 } else { 0 }
}
pub fn evaluate_market_rule_297(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 18;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.4;
    if enough_items && seller_ok && ratio_ok { 21 } else { 0 }
}
pub fn evaluate_market_rule_298(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 19;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.6;
    if enough_items && seller_ok && ratio_ok { 34 } else { 0 }
}
pub fn evaluate_market_rule_299(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 20;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.8;
    if enough_items && seller_ok && ratio_ok { 47 } else { 0 }
}
pub fn evaluate_market_rule_300(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 1;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.0;
    if enough_items && seller_ok && ratio_ok { 60 } else { 0 }
}
pub fn evaluate_market_rule_301(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 2;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.2;
    if enough_items && seller_ok && ratio_ok { 73 } else { 0 }
}
pub fn evaluate_market_rule_302(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 3;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.4;
    if enough_items && seller_ok && ratio_ok { 6 } else { 0 }
}
pub fn evaluate_market_rule_303(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 4;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.6;
    if enough_items && seller_ok && ratio_ok { 19 } else { 0 }
}
pub fn evaluate_market_rule_304(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 5;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.8;
    if enough_items && seller_ok && ratio_ok { 32 } else { 0 }
}
pub fn evaluate_market_rule_305(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 6;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.0;
    if enough_items && seller_ok && ratio_ok { 45 } else { 0 }
}
pub fn evaluate_market_rule_306(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 7;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.2;
    if enough_items && seller_ok && ratio_ok { 58 } else { 0 }
}
pub fn evaluate_market_rule_307(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 8;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.4;
    if enough_items && seller_ok && ratio_ok { 71 } else { 0 }
}
pub fn evaluate_market_rule_308(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 9;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.6;
    if enough_items && seller_ok && ratio_ok { 4 } else { 0 }
}
pub fn evaluate_market_rule_309(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 10;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.8;
    if enough_items && seller_ok && ratio_ok { 17 } else { 0 }
}
pub fn evaluate_market_rule_310(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 11;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.0;
    if enough_items && seller_ok && ratio_ok { 30 } else { 0 }
}
pub fn evaluate_market_rule_311(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 12;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.2;
    if enough_items && seller_ok && ratio_ok { 43 } else { 0 }
}
pub fn evaluate_market_rule_312(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 13;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.4;
    if enough_items && seller_ok && ratio_ok { 56 } else { 0 }
}
pub fn evaluate_market_rule_313(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 14;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.6;
    if enough_items && seller_ok && ratio_ok { 69 } else { 0 }
}
pub fn evaluate_market_rule_314(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 15;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.8;
    if enough_items && seller_ok && ratio_ok { 2 } else { 0 }
}
pub fn evaluate_market_rule_315(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 16;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.0;
    if enough_items && seller_ok && ratio_ok { 15 } else { 0 }
}
pub fn evaluate_market_rule_316(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 17;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.2;
    if enough_items && seller_ok && ratio_ok { 28 } else { 0 }
}
pub fn evaluate_market_rule_317(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 18;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.4;
    if enough_items && seller_ok && ratio_ok { 41 } else { 0 }
}
pub fn evaluate_market_rule_318(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 19;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.6;
    if enough_items && seller_ok && ratio_ok { 54 } else { 0 }
}
pub fn evaluate_market_rule_319(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 20;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.8;
    if enough_items && seller_ok && ratio_ok { 67 } else { 0 }
}
pub fn evaluate_market_rule_320(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 1;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 1e+01;
    if enough_items && seller_ok && ratio_ok { 0 } else { 0 }
}
pub fn evaluate_market_rule_321(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 2;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 1e+01;
    if enough_items && seller_ok && ratio_ok { 13 } else { 0 }
}
pub fn evaluate_market_rule_322(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 3;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 1e+01;
    if enough_items && seller_ok && ratio_ok { 26 } else { 0 }
}
pub fn evaluate_market_rule_323(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 4;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 39 } else { 0 }
}
pub fn evaluate_market_rule_324(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 5;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 52 } else { 0 }
}
pub fn evaluate_market_rule_325(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 6;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 65 } else { 0 }
}
pub fn evaluate_market_rule_326(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 7;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 78 } else { 0 }
}
pub fn evaluate_market_rule_327(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 8;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 11 } else { 0 }
}
pub fn evaluate_market_rule_328(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 9;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 24 } else { 0 }
}
pub fn evaluate_market_rule_329(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 10;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 37 } else { 0 }
}
pub fn evaluate_market_rule_330(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 11;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 50 } else { 0 }
}
pub fn evaluate_market_rule_331(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 12;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 63 } else { 0 }
}
pub fn evaluate_market_rule_332(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 13;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 76 } else { 0 }
}
pub fn evaluate_market_rule_333(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 14;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 9 } else { 0 }
}
pub fn evaluate_market_rule_334(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 15;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 22 } else { 0 }
}
pub fn evaluate_market_rule_335(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 16;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 35 } else { 0 }
}
pub fn evaluate_market_rule_336(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 17;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 48 } else { 0 }
}
pub fn evaluate_market_rule_337(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 18;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 61 } else { 0 }
}
pub fn evaluate_market_rule_338(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 19;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 74 } else { 0 }
}
pub fn evaluate_market_rule_339(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 20;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 7 } else { 0 }
}
pub fn evaluate_market_rule_340(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 1;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 20 } else { 0 }
}
pub fn evaluate_market_rule_341(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 2;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 33 } else { 0 }
}
pub fn evaluate_market_rule_342(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 3;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 46 } else { 0 }
}
pub fn evaluate_market_rule_343(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 4;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 59 } else { 0 }
}
pub fn evaluate_market_rule_344(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 5;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 72 } else { 0 }
}
pub fn evaluate_market_rule_345(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 6;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 5 } else { 0 }
}
pub fn evaluate_market_rule_346(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 7;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 18 } else { 0 }
}
pub fn evaluate_market_rule_347(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 8;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 31 } else { 0 }
}
pub fn evaluate_market_rule_348(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 9;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.6e+01;
    if enough_items && seller_ok && ratio_ok { 44 } else { 0 }
}
pub fn evaluate_market_rule_349(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 10;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.6e+01;
    if enough_items && seller_ok && ratio_ok { 57 } else { 0 }
}
pub fn evaluate_market_rule_350(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 11;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.0;
    if enough_items && seller_ok && ratio_ok { 70 } else { 0 }
}
pub fn evaluate_market_rule_351(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 12;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.2;
    if enough_items && seller_ok && ratio_ok { 3 } else { 0 }
}
pub fn evaluate_market_rule_352(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 13;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.4;
    if enough_items && seller_ok && ratio_ok { 16 } else { 0 }
}
pub fn evaluate_market_rule_353(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 14;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.6;
    if enough_items && seller_ok && ratio_ok { 29 } else { 0 }
}
pub fn evaluate_market_rule_354(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 15;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.8;
    if enough_items && seller_ok && ratio_ok { 42 } else { 0 }
}
pub fn evaluate_market_rule_355(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 16;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.0;
    if enough_items && seller_ok && ratio_ok { 55 } else { 0 }
}
pub fn evaluate_market_rule_356(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 17;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.2;
    if enough_items && seller_ok && ratio_ok { 68 } else { 0 }
}
pub fn evaluate_market_rule_357(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 18;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.4;
    if enough_items && seller_ok && ratio_ok { 1 } else { 0 }
}
pub fn evaluate_market_rule_358(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 19;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.6;
    if enough_items && seller_ok && ratio_ok { 14 } else { 0 }
}
pub fn evaluate_market_rule_359(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 20;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.8;
    if enough_items && seller_ok && ratio_ok { 27 } else { 0 }
}
pub fn evaluate_market_rule_360(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 1;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.0;
    if enough_items && seller_ok && ratio_ok { 40 } else { 0 }
}
pub fn evaluate_market_rule_361(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 2;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.2;
    if enough_items && seller_ok && ratio_ok { 53 } else { 0 }
}
pub fn evaluate_market_rule_362(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 3;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.4;
    if enough_items && seller_ok && ratio_ok { 66 } else { 0 }
}
pub fn evaluate_market_rule_363(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 4;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.6;
    if enough_items && seller_ok && ratio_ok { 79 } else { 0 }
}
pub fn evaluate_market_rule_364(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 5;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.8;
    if enough_items && seller_ok && ratio_ok { 12 } else { 0 }
}
pub fn evaluate_market_rule_365(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 6;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.0;
    if enough_items && seller_ok && ratio_ok { 25 } else { 0 }
}
pub fn evaluate_market_rule_366(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 7;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.2;
    if enough_items && seller_ok && ratio_ok { 38 } else { 0 }
}
pub fn evaluate_market_rule_367(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 8;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.4;
    if enough_items && seller_ok && ratio_ok { 51 } else { 0 }
}
pub fn evaluate_market_rule_368(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 9;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.6;
    if enough_items && seller_ok && ratio_ok { 64 } else { 0 }
}
pub fn evaluate_market_rule_369(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 10;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.8;
    if enough_items && seller_ok && ratio_ok { 77 } else { 0 }
}
pub fn evaluate_market_rule_370(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 11;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.0;
    if enough_items && seller_ok && ratio_ok { 10 } else { 0 }
}
pub fn evaluate_market_rule_371(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 12;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.2;
    if enough_items && seller_ok && ratio_ok { 23 } else { 0 }
}
pub fn evaluate_market_rule_372(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 13;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.4;
    if enough_items && seller_ok && ratio_ok { 36 } else { 0 }
}
pub fn evaluate_market_rule_373(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 14;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.6;
    if enough_items && seller_ok && ratio_ok { 49 } else { 0 }
}
pub fn evaluate_market_rule_374(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 15;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.8;
    if enough_items && seller_ok && ratio_ok { 62 } else { 0 }
}
pub fn evaluate_market_rule_375(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 16;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.0;
    if enough_items && seller_ok && ratio_ok { 75 } else { 0 }
}
pub fn evaluate_market_rule_376(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 17;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.2;
    if enough_items && seller_ok && ratio_ok { 8 } else { 0 }
}
pub fn evaluate_market_rule_377(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 18;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.4;
    if enough_items && seller_ok && ratio_ok { 21 } else { 0 }
}
pub fn evaluate_market_rule_378(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 19;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.6;
    if enough_items && seller_ok && ratio_ok { 34 } else { 0 }
}
pub fn evaluate_market_rule_379(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 20;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.8;
    if enough_items && seller_ok && ratio_ok { 47 } else { 0 }
}
pub fn evaluate_market_rule_380(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 1;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.0;
    if enough_items && seller_ok && ratio_ok { 60 } else { 0 }
}
pub fn evaluate_market_rule_381(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 2;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.2;
    if enough_items && seller_ok && ratio_ok { 73 } else { 0 }
}
pub fn evaluate_market_rule_382(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 3;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.4;
    if enough_items && seller_ok && ratio_ok { 6 } else { 0 }
}
pub fn evaluate_market_rule_383(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 4;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.6;
    if enough_items && seller_ok && ratio_ok { 19 } else { 0 }
}
pub fn evaluate_market_rule_384(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 5;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.8;
    if enough_items && seller_ok && ratio_ok { 32 } else { 0 }
}
pub fn evaluate_market_rule_385(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 6;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.0;
    if enough_items && seller_ok && ratio_ok { 45 } else { 0 }
}
pub fn evaluate_market_rule_386(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 7;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.2;
    if enough_items && seller_ok && ratio_ok { 58 } else { 0 }
}
pub fn evaluate_market_rule_387(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 8;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.4;
    if enough_items && seller_ok && ratio_ok { 71 } else { 0 }
}
pub fn evaluate_market_rule_388(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 9;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.6;
    if enough_items && seller_ok && ratio_ok { 4 } else { 0 }
}
pub fn evaluate_market_rule_389(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 10;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.8;
    if enough_items && seller_ok && ratio_ok { 17 } else { 0 }
}
pub fn evaluate_market_rule_390(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 11;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 1e+01;
    if enough_items && seller_ok && ratio_ok { 30 } else { 0 }
}
pub fn evaluate_market_rule_391(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 12;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 1e+01;
    if enough_items && seller_ok && ratio_ok { 43 } else { 0 }
}
pub fn evaluate_market_rule_392(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 13;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 1e+01;
    if enough_items && seller_ok && ratio_ok { 56 } else { 0 }
}
pub fn evaluate_market_rule_393(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 14;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 69 } else { 0 }
}
pub fn evaluate_market_rule_394(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 15;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 2 } else { 0 }
}
pub fn evaluate_market_rule_395(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 16;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 15 } else { 0 }
}
pub fn evaluate_market_rule_396(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 17;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 28 } else { 0 }
}
pub fn evaluate_market_rule_397(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 18;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 41 } else { 0 }
}
pub fn evaluate_market_rule_398(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 19;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 54 } else { 0 }
}
pub fn evaluate_market_rule_399(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 20;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 67 } else { 0 }
}
pub fn evaluate_market_rule_400(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 1;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 0 } else { 0 }
}
pub fn evaluate_market_rule_401(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 2;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 13 } else { 0 }
}
pub fn evaluate_market_rule_402(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 3;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 26 } else { 0 }
}
pub fn evaluate_market_rule_403(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 4;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 39 } else { 0 }
}
pub fn evaluate_market_rule_404(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 5;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 52 } else { 0 }
}
pub fn evaluate_market_rule_405(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 6;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 65 } else { 0 }
}
pub fn evaluate_market_rule_406(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 7;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 78 } else { 0 }
}
pub fn evaluate_market_rule_407(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 8;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 11 } else { 0 }
}
pub fn evaluate_market_rule_408(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 9;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 24 } else { 0 }
}
pub fn evaluate_market_rule_409(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 10;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 37 } else { 0 }
}
pub fn evaluate_market_rule_410(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 11;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 50 } else { 0 }
}
pub fn evaluate_market_rule_411(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 12;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 63 } else { 0 }
}
pub fn evaluate_market_rule_412(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 13;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 76 } else { 0 }
}
pub fn evaluate_market_rule_413(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 14;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 9 } else { 0 }
}
pub fn evaluate_market_rule_414(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 15;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 22 } else { 0 }
}
pub fn evaluate_market_rule_415(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 16;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 35 } else { 0 }
}
pub fn evaluate_market_rule_416(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 17;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 48 } else { 0 }
}
pub fn evaluate_market_rule_417(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 18;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 61 } else { 0 }
}
pub fn evaluate_market_rule_418(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 19;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.6e+01;
    if enough_items && seller_ok && ratio_ok { 74 } else { 0 }
}
pub fn evaluate_market_rule_419(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 20;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.6e+01;
    if enough_items && seller_ok && ratio_ok { 7 } else { 0 }
}
pub fn evaluate_market_rule_420(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 1;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.0;
    if enough_items && seller_ok && ratio_ok { 20 } else { 0 }
}
pub fn evaluate_market_rule_421(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 2;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.2;
    if enough_items && seller_ok && ratio_ok { 33 } else { 0 }
}
pub fn evaluate_market_rule_422(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 3;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.4;
    if enough_items && seller_ok && ratio_ok { 46 } else { 0 }
}
pub fn evaluate_market_rule_423(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 4;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.6;
    if enough_items && seller_ok && ratio_ok { 59 } else { 0 }
}
pub fn evaluate_market_rule_424(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 5;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.8;
    if enough_items && seller_ok && ratio_ok { 72 } else { 0 }
}
pub fn evaluate_market_rule_425(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 6;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.0;
    if enough_items && seller_ok && ratio_ok { 5 } else { 0 }
}
pub fn evaluate_market_rule_426(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 7;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.2;
    if enough_items && seller_ok && ratio_ok { 18 } else { 0 }
}
pub fn evaluate_market_rule_427(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 8;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.4;
    if enough_items && seller_ok && ratio_ok { 31 } else { 0 }
}
pub fn evaluate_market_rule_428(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 9;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.6;
    if enough_items && seller_ok && ratio_ok { 44 } else { 0 }
}
pub fn evaluate_market_rule_429(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 10;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.8;
    if enough_items && seller_ok && ratio_ok { 57 } else { 0 }
}
pub fn evaluate_market_rule_430(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 11;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.0;
    if enough_items && seller_ok && ratio_ok { 70 } else { 0 }
}
pub fn evaluate_market_rule_431(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 12;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.2;
    if enough_items && seller_ok && ratio_ok { 3 } else { 0 }
}
pub fn evaluate_market_rule_432(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 13;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.4;
    if enough_items && seller_ok && ratio_ok { 16 } else { 0 }
}
pub fn evaluate_market_rule_433(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 14;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.6;
    if enough_items && seller_ok && ratio_ok { 29 } else { 0 }
}
pub fn evaluate_market_rule_434(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 15;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.8;
    if enough_items && seller_ok && ratio_ok { 42 } else { 0 }
}
pub fn evaluate_market_rule_435(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 16;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.0;
    if enough_items && seller_ok && ratio_ok { 55 } else { 0 }
}
pub fn evaluate_market_rule_436(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 17;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.2;
    if enough_items && seller_ok && ratio_ok { 68 } else { 0 }
}
pub fn evaluate_market_rule_437(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 18;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.4;
    if enough_items && seller_ok && ratio_ok { 1 } else { 0 }
}
pub fn evaluate_market_rule_438(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 19;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.6;
    if enough_items && seller_ok && ratio_ok { 14 } else { 0 }
}
pub fn evaluate_market_rule_439(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 20;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.8;
    if enough_items && seller_ok && ratio_ok { 27 } else { 0 }
}
pub fn evaluate_market_rule_440(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 1;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.0;
    if enough_items && seller_ok && ratio_ok { 40 } else { 0 }
}
pub fn evaluate_market_rule_441(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 2;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.2;
    if enough_items && seller_ok && ratio_ok { 53 } else { 0 }
}
pub fn evaluate_market_rule_442(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 3;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.4;
    if enough_items && seller_ok && ratio_ok { 66 } else { 0 }
}
pub fn evaluate_market_rule_443(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 4;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.6;
    if enough_items && seller_ok && ratio_ok { 79 } else { 0 }
}
pub fn evaluate_market_rule_444(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 5;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.8;
    if enough_items && seller_ok && ratio_ok { 12 } else { 0 }
}
pub fn evaluate_market_rule_445(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 6;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.0;
    if enough_items && seller_ok && ratio_ok { 25 } else { 0 }
}
pub fn evaluate_market_rule_446(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 7;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.2;
    if enough_items && seller_ok && ratio_ok { 38 } else { 0 }
}
pub fn evaluate_market_rule_447(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 8;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.4;
    if enough_items && seller_ok && ratio_ok { 51 } else { 0 }
}
pub fn evaluate_market_rule_448(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 9;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.6;
    if enough_items && seller_ok && ratio_ok { 64 } else { 0 }
}
pub fn evaluate_market_rule_449(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 10;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.8;
    if enough_items && seller_ok && ratio_ok { 77 } else { 0 }
}
pub fn evaluate_market_rule_450(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 11;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.0;
    if enough_items && seller_ok && ratio_ok { 10 } else { 0 }
}
pub fn evaluate_market_rule_451(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 12;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.2;
    if enough_items && seller_ok && ratio_ok { 23 } else { 0 }
}
pub fn evaluate_market_rule_452(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 13;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.4;
    if enough_items && seller_ok && ratio_ok { 36 } else { 0 }
}
pub fn evaluate_market_rule_453(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 14;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.6;
    if enough_items && seller_ok && ratio_ok { 49 } else { 0 }
}
pub fn evaluate_market_rule_454(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 15;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.8;
    if enough_items && seller_ok && ratio_ok { 62 } else { 0 }
}
pub fn evaluate_market_rule_455(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 16;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.0;
    if enough_items && seller_ok && ratio_ok { 75 } else { 0 }
}
pub fn evaluate_market_rule_456(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 17;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.2;
    if enough_items && seller_ok && ratio_ok { 8 } else { 0 }
}
pub fn evaluate_market_rule_457(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 18;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.4;
    if enough_items && seller_ok && ratio_ok { 21 } else { 0 }
}
pub fn evaluate_market_rule_458(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 19;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.6;
    if enough_items && seller_ok && ratio_ok { 34 } else { 0 }
}
pub fn evaluate_market_rule_459(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 20;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.8;
    if enough_items && seller_ok && ratio_ok { 47 } else { 0 }
}
pub fn evaluate_market_rule_460(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 1;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 1e+01;
    if enough_items && seller_ok && ratio_ok { 60 } else { 0 }
}
pub fn evaluate_market_rule_461(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 2;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 1e+01;
    if enough_items && seller_ok && ratio_ok { 73 } else { 0 }
}
pub fn evaluate_market_rule_462(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 3;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 1e+01;
    if enough_items && seller_ok && ratio_ok { 6 } else { 0 }
}
pub fn evaluate_market_rule_463(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 4;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 19 } else { 0 }
}
pub fn evaluate_market_rule_464(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 5;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 32 } else { 0 }
}
pub fn evaluate_market_rule_465(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 6;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 45 } else { 0 }
}
pub fn evaluate_market_rule_466(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 7;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 58 } else { 0 }
}
pub fn evaluate_market_rule_467(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 8;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 71 } else { 0 }
}
pub fn evaluate_market_rule_468(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 9;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 4 } else { 0 }
}
pub fn evaluate_market_rule_469(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 10;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 17 } else { 0 }
}
pub fn evaluate_market_rule_470(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 11;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 30 } else { 0 }
}
pub fn evaluate_market_rule_471(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 12;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 43 } else { 0 }
}
pub fn evaluate_market_rule_472(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 13;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 56 } else { 0 }
}
pub fn evaluate_market_rule_473(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 14;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 69 } else { 0 }
}
pub fn evaluate_market_rule_474(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 15;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 2 } else { 0 }
}
pub fn evaluate_market_rule_475(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 16;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 15 } else { 0 }
}
pub fn evaluate_market_rule_476(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 17;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 28 } else { 0 }
}
pub fn evaluate_market_rule_477(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 18;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 41 } else { 0 }
}
pub fn evaluate_market_rule_478(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 19;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 54 } else { 0 }
}
pub fn evaluate_market_rule_479(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 20;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 67 } else { 0 }
}
pub fn evaluate_market_rule_480(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 1;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 0 } else { 0 }
}
pub fn evaluate_market_rule_481(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 2;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 13 } else { 0 }
}
pub fn evaluate_market_rule_482(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 3;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 26 } else { 0 }
}
pub fn evaluate_market_rule_483(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 4;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 39 } else { 0 }
}
pub fn evaluate_market_rule_484(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 5;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 52 } else { 0 }
}
pub fn evaluate_market_rule_485(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 6;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 65 } else { 0 }
}
pub fn evaluate_market_rule_486(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 7;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 78 } else { 0 }
}
pub fn evaluate_market_rule_487(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 8;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 11 } else { 0 }
}
pub fn evaluate_market_rule_488(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 9;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.6e+01;
    if enough_items && seller_ok && ratio_ok { 24 } else { 0 }
}
pub fn evaluate_market_rule_489(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 10;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.6e+01;
    if enough_items && seller_ok && ratio_ok { 37 } else { 0 }
}
pub fn evaluate_market_rule_490(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 11;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.0;
    if enough_items && seller_ok && ratio_ok { 50 } else { 0 }
}
pub fn evaluate_market_rule_491(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 12;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.2;
    if enough_items && seller_ok && ratio_ok { 63 } else { 0 }
}
pub fn evaluate_market_rule_492(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 13;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.4;
    if enough_items && seller_ok && ratio_ok { 76 } else { 0 }
}
pub fn evaluate_market_rule_493(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 14;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.6;
    if enough_items && seller_ok && ratio_ok { 9 } else { 0 }
}
pub fn evaluate_market_rule_494(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 15;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.8;
    if enough_items && seller_ok && ratio_ok { 22 } else { 0 }
}
pub fn evaluate_market_rule_495(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 16;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.0;
    if enough_items && seller_ok && ratio_ok { 35 } else { 0 }
}
pub fn evaluate_market_rule_496(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 17;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.2;
    if enough_items && seller_ok && ratio_ok { 48 } else { 0 }
}
pub fn evaluate_market_rule_497(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 18;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.4;
    if enough_items && seller_ok && ratio_ok { 61 } else { 0 }
}
pub fn evaluate_market_rule_498(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 19;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.6;
    if enough_items && seller_ok && ratio_ok { 74 } else { 0 }
}
pub fn evaluate_market_rule_499(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 20;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.8;
    if enough_items && seller_ok && ratio_ok { 7 } else { 0 }
}
pub fn evaluate_market_rule_500(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 1;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.0;
    if enough_items && seller_ok && ratio_ok { 20 } else { 0 }
}
pub fn evaluate_market_rule_501(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 2;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.2;
    if enough_items && seller_ok && ratio_ok { 33 } else { 0 }
}
pub fn evaluate_market_rule_502(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 3;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.4;
    if enough_items && seller_ok && ratio_ok { 46 } else { 0 }
}
pub fn evaluate_market_rule_503(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 4;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.6;
    if enough_items && seller_ok && ratio_ok { 59 } else { 0 }
}
pub fn evaluate_market_rule_504(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 5;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.8;
    if enough_items && seller_ok && ratio_ok { 72 } else { 0 }
}
pub fn evaluate_market_rule_505(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 6;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.0;
    if enough_items && seller_ok && ratio_ok { 5 } else { 0 }
}
pub fn evaluate_market_rule_506(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 7;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.2;
    if enough_items && seller_ok && ratio_ok { 18 } else { 0 }
}
pub fn evaluate_market_rule_507(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 8;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.4;
    if enough_items && seller_ok && ratio_ok { 31 } else { 0 }
}
pub fn evaluate_market_rule_508(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 9;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.6;
    if enough_items && seller_ok && ratio_ok { 44 } else { 0 }
}
pub fn evaluate_market_rule_509(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 10;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.8;
    if enough_items && seller_ok && ratio_ok { 57 } else { 0 }
}
pub fn evaluate_market_rule_510(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 11;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.0;
    if enough_items && seller_ok && ratio_ok { 70 } else { 0 }
}
pub fn evaluate_market_rule_511(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 12;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.2;
    if enough_items && seller_ok && ratio_ok { 3 } else { 0 }
}
pub fn evaluate_market_rule_512(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 13;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.4;
    if enough_items && seller_ok && ratio_ok { 16 } else { 0 }
}
pub fn evaluate_market_rule_513(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 14;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.6;
    if enough_items && seller_ok && ratio_ok { 29 } else { 0 }
}
pub fn evaluate_market_rule_514(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 15;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.8;
    if enough_items && seller_ok && ratio_ok { 42 } else { 0 }
}
pub fn evaluate_market_rule_515(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 16;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.0;
    if enough_items && seller_ok && ratio_ok { 55 } else { 0 }
}
pub fn evaluate_market_rule_516(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 17;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.2;
    if enough_items && seller_ok && ratio_ok { 68 } else { 0 }
}
pub fn evaluate_market_rule_517(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 18;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.4;
    if enough_items && seller_ok && ratio_ok { 1 } else { 0 }
}
pub fn evaluate_market_rule_518(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 19;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.6;
    if enough_items && seller_ok && ratio_ok { 14 } else { 0 }
}
pub fn evaluate_market_rule_519(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 20;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.8;
    if enough_items && seller_ok && ratio_ok { 27 } else { 0 }
}
pub fn evaluate_market_rule_520(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 1;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.0;
    if enough_items && seller_ok && ratio_ok { 40 } else { 0 }
}
pub fn evaluate_market_rule_521(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 2;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.2;
    if enough_items && seller_ok && ratio_ok { 53 } else { 0 }
}
pub fn evaluate_market_rule_522(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 3;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.4;
    if enough_items && seller_ok && ratio_ok { 66 } else { 0 }
}
pub fn evaluate_market_rule_523(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 4;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.6;
    if enough_items && seller_ok && ratio_ok { 79 } else { 0 }
}
pub fn evaluate_market_rule_524(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 5;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.8;
    if enough_items && seller_ok && ratio_ok { 12 } else { 0 }
}
pub fn evaluate_market_rule_525(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 6;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.0;
    if enough_items && seller_ok && ratio_ok { 25 } else { 0 }
}
pub fn evaluate_market_rule_526(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 7;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.2;
    if enough_items && seller_ok && ratio_ok { 38 } else { 0 }
}
pub fn evaluate_market_rule_527(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 8;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.4;
    if enough_items && seller_ok && ratio_ok { 51 } else { 0 }
}
pub fn evaluate_market_rule_528(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 9;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.6;
    if enough_items && seller_ok && ratio_ok { 64 } else { 0 }
}
pub fn evaluate_market_rule_529(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 10;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.8;
    if enough_items && seller_ok && ratio_ok { 77 } else { 0 }
}
pub fn evaluate_market_rule_530(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 11;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 1e+01;
    if enough_items && seller_ok && ratio_ok { 10 } else { 0 }
}
pub fn evaluate_market_rule_531(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 12;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 1e+01;
    if enough_items && seller_ok && ratio_ok { 23 } else { 0 }
}
pub fn evaluate_market_rule_532(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 13;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 1e+01;
    if enough_items && seller_ok && ratio_ok { 36 } else { 0 }
}
pub fn evaluate_market_rule_533(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 14;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 49 } else { 0 }
}
pub fn evaluate_market_rule_534(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 15;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 62 } else { 0 }
}
pub fn evaluate_market_rule_535(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 16;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 75 } else { 0 }
}
pub fn evaluate_market_rule_536(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 17;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 8 } else { 0 }
}
pub fn evaluate_market_rule_537(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 18;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 21 } else { 0 }
}
pub fn evaluate_market_rule_538(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 19;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 34 } else { 0 }
}
pub fn evaluate_market_rule_539(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 20;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 47 } else { 0 }
}
pub fn evaluate_market_rule_540(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 1;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 60 } else { 0 }
}
pub fn evaluate_market_rule_541(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 2;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 73 } else { 0 }
}
pub fn evaluate_market_rule_542(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 3;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 6 } else { 0 }
}
pub fn evaluate_market_rule_543(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 4;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 19 } else { 0 }
}
pub fn evaluate_market_rule_544(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 5;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 32 } else { 0 }
}
pub fn evaluate_market_rule_545(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 6;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 45 } else { 0 }
}
pub fn evaluate_market_rule_546(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 7;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 58 } else { 0 }
}
pub fn evaluate_market_rule_547(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 8;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 71 } else { 0 }
}
pub fn evaluate_market_rule_548(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 9;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 4 } else { 0 }
}
pub fn evaluate_market_rule_549(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 10;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 17 } else { 0 }
}
pub fn evaluate_market_rule_550(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 11;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 30 } else { 0 }
}
pub fn evaluate_market_rule_551(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 12;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 43 } else { 0 }
}
pub fn evaluate_market_rule_552(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 13;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 56 } else { 0 }
}
pub fn evaluate_market_rule_553(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 14;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 69 } else { 0 }
}
pub fn evaluate_market_rule_554(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 15;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 2 } else { 0 }
}
pub fn evaluate_market_rule_555(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 16;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 15 } else { 0 }
}
pub fn evaluate_market_rule_556(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 17;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 28 } else { 0 }
}
pub fn evaluate_market_rule_557(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 18;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 41 } else { 0 }
}
pub fn evaluate_market_rule_558(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 19;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.6e+01;
    if enough_items && seller_ok && ratio_ok { 54 } else { 0 }
}
pub fn evaluate_market_rule_559(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 20;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.6e+01;
    if enough_items && seller_ok && ratio_ok { 67 } else { 0 }
}
pub fn evaluate_market_rule_560(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 1;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.0;
    if enough_items && seller_ok && ratio_ok { 0 } else { 0 }
}
pub fn evaluate_market_rule_561(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 2;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.2;
    if enough_items && seller_ok && ratio_ok { 13 } else { 0 }
}
pub fn evaluate_market_rule_562(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 3;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.4;
    if enough_items && seller_ok && ratio_ok { 26 } else { 0 }
}
pub fn evaluate_market_rule_563(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 4;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.6;
    if enough_items && seller_ok && ratio_ok { 39 } else { 0 }
}
pub fn evaluate_market_rule_564(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 5;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.8;
    if enough_items && seller_ok && ratio_ok { 52 } else { 0 }
}
pub fn evaluate_market_rule_565(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 6;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.0;
    if enough_items && seller_ok && ratio_ok { 65 } else { 0 }
}
pub fn evaluate_market_rule_566(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 7;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.2;
    if enough_items && seller_ok && ratio_ok { 78 } else { 0 }
}
pub fn evaluate_market_rule_567(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 8;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.4;
    if enough_items && seller_ok && ratio_ok { 11 } else { 0 }
}
pub fn evaluate_market_rule_568(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 9;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.6;
    if enough_items && seller_ok && ratio_ok { 24 } else { 0 }
}
pub fn evaluate_market_rule_569(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 10;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.8;
    if enough_items && seller_ok && ratio_ok { 37 } else { 0 }
}
pub fn evaluate_market_rule_570(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 11;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.0;
    if enough_items && seller_ok && ratio_ok { 50 } else { 0 }
}
pub fn evaluate_market_rule_571(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 12;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.2;
    if enough_items && seller_ok && ratio_ok { 63 } else { 0 }
}
pub fn evaluate_market_rule_572(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 13;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.4;
    if enough_items && seller_ok && ratio_ok { 76 } else { 0 }
}
pub fn evaluate_market_rule_573(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 14;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.6;
    if enough_items && seller_ok && ratio_ok { 9 } else { 0 }
}
pub fn evaluate_market_rule_574(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 15;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.8;
    if enough_items && seller_ok && ratio_ok { 22 } else { 0 }
}
pub fn evaluate_market_rule_575(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 16;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.0;
    if enough_items && seller_ok && ratio_ok { 35 } else { 0 }
}
pub fn evaluate_market_rule_576(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 17;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.2;
    if enough_items && seller_ok && ratio_ok { 48 } else { 0 }
}
pub fn evaluate_market_rule_577(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 18;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.4;
    if enough_items && seller_ok && ratio_ok { 61 } else { 0 }
}
pub fn evaluate_market_rule_578(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 19;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.6;
    if enough_items && seller_ok && ratio_ok { 74 } else { 0 }
}
pub fn evaluate_market_rule_579(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 20;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.8;
    if enough_items && seller_ok && ratio_ok { 7 } else { 0 }
}
pub fn evaluate_market_rule_580(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 1;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.0;
    if enough_items && seller_ok && ratio_ok { 20 } else { 0 }
}
pub fn evaluate_market_rule_581(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 2;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.2;
    if enough_items && seller_ok && ratio_ok { 33 } else { 0 }
}
pub fn evaluate_market_rule_582(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 3;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.4;
    if enough_items && seller_ok && ratio_ok { 46 } else { 0 }
}
pub fn evaluate_market_rule_583(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 4;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.6;
    if enough_items && seller_ok && ratio_ok { 59 } else { 0 }
}
pub fn evaluate_market_rule_584(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 5;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.8;
    if enough_items && seller_ok && ratio_ok { 72 } else { 0 }
}
pub fn evaluate_market_rule_585(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 6;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.0;
    if enough_items && seller_ok && ratio_ok { 5 } else { 0 }
}
pub fn evaluate_market_rule_586(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 7;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.2;
    if enough_items && seller_ok && ratio_ok { 18 } else { 0 }
}
pub fn evaluate_market_rule_587(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 8;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.4;
    if enough_items && seller_ok && ratio_ok { 31 } else { 0 }
}
pub fn evaluate_market_rule_588(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 9;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.6;
    if enough_items && seller_ok && ratio_ok { 44 } else { 0 }
}
pub fn evaluate_market_rule_589(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 10;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.8;
    if enough_items && seller_ok && ratio_ok { 57 } else { 0 }
}
pub fn evaluate_market_rule_590(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 11;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.0;
    if enough_items && seller_ok && ratio_ok { 70 } else { 0 }
}
pub fn evaluate_market_rule_591(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 12;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.2;
    if enough_items && seller_ok && ratio_ok { 3 } else { 0 }
}
pub fn evaluate_market_rule_592(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 13;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.4;
    if enough_items && seller_ok && ratio_ok { 16 } else { 0 }
}
pub fn evaluate_market_rule_593(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 14;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.6;
    if enough_items && seller_ok && ratio_ok { 29 } else { 0 }
}
pub fn evaluate_market_rule_594(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 15;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.8;
    if enough_items && seller_ok && ratio_ok { 42 } else { 0 }
}
pub fn evaluate_market_rule_595(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 16;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.0;
    if enough_items && seller_ok && ratio_ok { 55 } else { 0 }
}
pub fn evaluate_market_rule_596(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 17;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.2;
    if enough_items && seller_ok && ratio_ok { 68 } else { 0 }
}
pub fn evaluate_market_rule_597(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 18;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.4;
    if enough_items && seller_ok && ratio_ok { 1 } else { 0 }
}
pub fn evaluate_market_rule_598(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 19;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.6;
    if enough_items && seller_ok && ratio_ok { 14 } else { 0 }
}
pub fn evaluate_market_rule_599(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 20;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.8;
    if enough_items && seller_ok && ratio_ok { 27 } else { 0 }
}
pub fn evaluate_market_rule_600(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 1;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 1e+01;
    if enough_items && seller_ok && ratio_ok { 40 } else { 0 }
}
pub fn evaluate_market_rule_601(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 2;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 1e+01;
    if enough_items && seller_ok && ratio_ok { 53 } else { 0 }
}
pub fn evaluate_market_rule_602(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 3;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 1e+01;
    if enough_items && seller_ok && ratio_ok { 66 } else { 0 }
}
pub fn evaluate_market_rule_603(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 4;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 79 } else { 0 }
}
pub fn evaluate_market_rule_604(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 5;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 12 } else { 0 }
}
pub fn evaluate_market_rule_605(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 6;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 25 } else { 0 }
}
pub fn evaluate_market_rule_606(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 7;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 38 } else { 0 }
}
pub fn evaluate_market_rule_607(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 8;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 51 } else { 0 }
}
pub fn evaluate_market_rule_608(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 9;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 64 } else { 0 }
}
pub fn evaluate_market_rule_609(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 10;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 77 } else { 0 }
}
pub fn evaluate_market_rule_610(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 11;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 10 } else { 0 }
}
pub fn evaluate_market_rule_611(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 12;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 23 } else { 0 }
}
pub fn evaluate_market_rule_612(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 13;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 36 } else { 0 }
}
pub fn evaluate_market_rule_613(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 14;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 49 } else { 0 }
}
pub fn evaluate_market_rule_614(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 15;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 62 } else { 0 }
}
pub fn evaluate_market_rule_615(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 16;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 75 } else { 0 }
}
pub fn evaluate_market_rule_616(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 17;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 8 } else { 0 }
}
pub fn evaluate_market_rule_617(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 18;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 21 } else { 0 }
}
pub fn evaluate_market_rule_618(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 19;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 34 } else { 0 }
}
pub fn evaluate_market_rule_619(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 20;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 47 } else { 0 }
}
pub fn evaluate_market_rule_620(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 1;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 60 } else { 0 }
}
pub fn evaluate_market_rule_621(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 2;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 73 } else { 0 }
}
pub fn evaluate_market_rule_622(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 3;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 6 } else { 0 }
}
pub fn evaluate_market_rule_623(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 4;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 19 } else { 0 }
}
pub fn evaluate_market_rule_624(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 5;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 32 } else { 0 }
}
pub fn evaluate_market_rule_625(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 6;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 45 } else { 0 }
}
pub fn evaluate_market_rule_626(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 7;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 58 } else { 0 }
}
pub fn evaluate_market_rule_627(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 8;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 71 } else { 0 }
}
pub fn evaluate_market_rule_628(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 9;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.6e+01;
    if enough_items && seller_ok && ratio_ok { 4 } else { 0 }
}
pub fn evaluate_market_rule_629(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 10;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.6e+01;
    if enough_items && seller_ok && ratio_ok { 17 } else { 0 }
}
pub fn evaluate_market_rule_630(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 11;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.0;
    if enough_items && seller_ok && ratio_ok { 30 } else { 0 }
}
pub fn evaluate_market_rule_631(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 12;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.2;
    if enough_items && seller_ok && ratio_ok { 43 } else { 0 }
}
pub fn evaluate_market_rule_632(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 13;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.4;
    if enough_items && seller_ok && ratio_ok { 56 } else { 0 }
}
pub fn evaluate_market_rule_633(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 14;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.6;
    if enough_items && seller_ok && ratio_ok { 69 } else { 0 }
}
pub fn evaluate_market_rule_634(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 15;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.8;
    if enough_items && seller_ok && ratio_ok { 2 } else { 0 }
}
pub fn evaluate_market_rule_635(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 16;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.0;
    if enough_items && seller_ok && ratio_ok { 15 } else { 0 }
}
pub fn evaluate_market_rule_636(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 17;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.2;
    if enough_items && seller_ok && ratio_ok { 28 } else { 0 }
}
pub fn evaluate_market_rule_637(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 18;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.4;
    if enough_items && seller_ok && ratio_ok { 41 } else { 0 }
}
pub fn evaluate_market_rule_638(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 19;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.6;
    if enough_items && seller_ok && ratio_ok { 54 } else { 0 }
}
pub fn evaluate_market_rule_639(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 20;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.8;
    if enough_items && seller_ok && ratio_ok { 67 } else { 0 }
}
pub fn evaluate_market_rule_640(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 1;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.0;
    if enough_items && seller_ok && ratio_ok { 0 } else { 0 }
}
pub fn evaluate_market_rule_641(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 2;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.2;
    if enough_items && seller_ok && ratio_ok { 13 } else { 0 }
}
pub fn evaluate_market_rule_642(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 3;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.4;
    if enough_items && seller_ok && ratio_ok { 26 } else { 0 }
}
pub fn evaluate_market_rule_643(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 4;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.6;
    if enough_items && seller_ok && ratio_ok { 39 } else { 0 }
}
pub fn evaluate_market_rule_644(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 5;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.8;
    if enough_items && seller_ok && ratio_ok { 52 } else { 0 }
}
pub fn evaluate_market_rule_645(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 6;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.0;
    if enough_items && seller_ok && ratio_ok { 65 } else { 0 }
}
pub fn evaluate_market_rule_646(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 7;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.2;
    if enough_items && seller_ok && ratio_ok { 78 } else { 0 }
}
pub fn evaluate_market_rule_647(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 8;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.4;
    if enough_items && seller_ok && ratio_ok { 11 } else { 0 }
}
pub fn evaluate_market_rule_648(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 9;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.6;
    if enough_items && seller_ok && ratio_ok { 24 } else { 0 }
}
pub fn evaluate_market_rule_649(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 10;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.8;
    if enough_items && seller_ok && ratio_ok { 37 } else { 0 }
}
pub fn evaluate_market_rule_650(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 11;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.0;
    if enough_items && seller_ok && ratio_ok { 50 } else { 0 }
}
pub fn evaluate_market_rule_651(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 12;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.2;
    if enough_items && seller_ok && ratio_ok { 63 } else { 0 }
}
pub fn evaluate_market_rule_652(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 13;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.4;
    if enough_items && seller_ok && ratio_ok { 76 } else { 0 }
}
pub fn evaluate_market_rule_653(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 14;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.6;
    if enough_items && seller_ok && ratio_ok { 9 } else { 0 }
}
pub fn evaluate_market_rule_654(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 15;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.8;
    if enough_items && seller_ok && ratio_ok { 22 } else { 0 }
}
pub fn evaluate_market_rule_655(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 16;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.0;
    if enough_items && seller_ok && ratio_ok { 35 } else { 0 }
}
pub fn evaluate_market_rule_656(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 17;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.2;
    if enough_items && seller_ok && ratio_ok { 48 } else { 0 }
}
pub fn evaluate_market_rule_657(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 18;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.4;
    if enough_items && seller_ok && ratio_ok { 61 } else { 0 }
}
pub fn evaluate_market_rule_658(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 19;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.6;
    if enough_items && seller_ok && ratio_ok { 74 } else { 0 }
}
pub fn evaluate_market_rule_659(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 20;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.8;
    if enough_items && seller_ok && ratio_ok { 7 } else { 0 }
}
pub fn evaluate_market_rule_660(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 1;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.0;
    if enough_items && seller_ok && ratio_ok { 20 } else { 0 }
}
pub fn evaluate_market_rule_661(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 2;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.2;
    if enough_items && seller_ok && ratio_ok { 33 } else { 0 }
}
pub fn evaluate_market_rule_662(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 3;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.4;
    if enough_items && seller_ok && ratio_ok { 46 } else { 0 }
}
pub fn evaluate_market_rule_663(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 4;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.6;
    if enough_items && seller_ok && ratio_ok { 59 } else { 0 }
}
pub fn evaluate_market_rule_664(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 5;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.8;
    if enough_items && seller_ok && ratio_ok { 72 } else { 0 }
}
pub fn evaluate_market_rule_665(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 6;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.0;
    if enough_items && seller_ok && ratio_ok { 5 } else { 0 }
}
pub fn evaluate_market_rule_666(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 7;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.2;
    if enough_items && seller_ok && ratio_ok { 18 } else { 0 }
}
pub fn evaluate_market_rule_667(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 8;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.4;
    if enough_items && seller_ok && ratio_ok { 31 } else { 0 }
}
pub fn evaluate_market_rule_668(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 9;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.6;
    if enough_items && seller_ok && ratio_ok { 44 } else { 0 }
}
pub fn evaluate_market_rule_669(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 10;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.8;
    if enough_items && seller_ok && ratio_ok { 57 } else { 0 }
}
pub fn evaluate_market_rule_670(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 11;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 1e+01;
    if enough_items && seller_ok && ratio_ok { 70 } else { 0 }
}
pub fn evaluate_market_rule_671(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 12;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 1e+01;
    if enough_items && seller_ok && ratio_ok { 3 } else { 0 }
}
pub fn evaluate_market_rule_672(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 13;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 1e+01;
    if enough_items && seller_ok && ratio_ok { 16 } else { 0 }
}
pub fn evaluate_market_rule_673(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 14;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 29 } else { 0 }
}
pub fn evaluate_market_rule_674(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 15;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 42 } else { 0 }
}
pub fn evaluate_market_rule_675(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 16;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 55 } else { 0 }
}
pub fn evaluate_market_rule_676(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 17;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 68 } else { 0 }
}
pub fn evaluate_market_rule_677(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 18;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 1 } else { 0 }
}
pub fn evaluate_market_rule_678(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 19;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 14 } else { 0 }
}
pub fn evaluate_market_rule_679(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 20;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 27 } else { 0 }
}
pub fn evaluate_market_rule_680(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 1;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 40 } else { 0 }
}
pub fn evaluate_market_rule_681(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 2;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 53 } else { 0 }
}
pub fn evaluate_market_rule_682(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 3;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 66 } else { 0 }
}
pub fn evaluate_market_rule_683(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 4;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 79 } else { 0 }
}
pub fn evaluate_market_rule_684(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 5;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 12 } else { 0 }
}
pub fn evaluate_market_rule_685(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 6;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 25 } else { 0 }
}
pub fn evaluate_market_rule_686(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 7;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 38 } else { 0 }
}
pub fn evaluate_market_rule_687(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 8;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 51 } else { 0 }
}
pub fn evaluate_market_rule_688(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 9;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 64 } else { 0 }
}
pub fn evaluate_market_rule_689(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 10;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 77 } else { 0 }
}
pub fn evaluate_market_rule_690(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 11;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 10 } else { 0 }
}
pub fn evaluate_market_rule_691(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 12;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 23 } else { 0 }
}
pub fn evaluate_market_rule_692(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 13;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 36 } else { 0 }
}
pub fn evaluate_market_rule_693(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 14;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 49 } else { 0 }
}
pub fn evaluate_market_rule_694(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 15;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 62 } else { 0 }
}
pub fn evaluate_market_rule_695(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 16;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 75 } else { 0 }
}
pub fn evaluate_market_rule_696(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 17;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 8 } else { 0 }
}
pub fn evaluate_market_rule_697(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 18;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 21 } else { 0 }
}
pub fn evaluate_market_rule_698(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 19;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.6e+01;
    if enough_items && seller_ok && ratio_ok { 34 } else { 0 }
}
pub fn evaluate_market_rule_699(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 20;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.6e+01;
    if enough_items && seller_ok && ratio_ok { 47 } else { 0 }
}
pub fn evaluate_market_rule_700(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 1;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.0;
    if enough_items && seller_ok && ratio_ok { 60 } else { 0 }
}
pub fn evaluate_market_rule_701(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 2;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.2;
    if enough_items && seller_ok && ratio_ok { 73 } else { 0 }
}
pub fn evaluate_market_rule_702(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 3;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.4;
    if enough_items && seller_ok && ratio_ok { 6 } else { 0 }
}
pub fn evaluate_market_rule_703(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 4;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.6;
    if enough_items && seller_ok && ratio_ok { 19 } else { 0 }
}
pub fn evaluate_market_rule_704(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 5;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.8;
    if enough_items && seller_ok && ratio_ok { 32 } else { 0 }
}
pub fn evaluate_market_rule_705(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 6;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.0;
    if enough_items && seller_ok && ratio_ok { 45 } else { 0 }
}
pub fn evaluate_market_rule_706(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 7;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.2;
    if enough_items && seller_ok && ratio_ok { 58 } else { 0 }
}
pub fn evaluate_market_rule_707(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 8;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.4;
    if enough_items && seller_ok && ratio_ok { 71 } else { 0 }
}
pub fn evaluate_market_rule_708(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 9;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.6;
    if enough_items && seller_ok && ratio_ok { 4 } else { 0 }
}
pub fn evaluate_market_rule_709(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 10;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.8;
    if enough_items && seller_ok && ratio_ok { 17 } else { 0 }
}
pub fn evaluate_market_rule_710(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 11;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.0;
    if enough_items && seller_ok && ratio_ok { 30 } else { 0 }
}
pub fn evaluate_market_rule_711(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 12;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.2;
    if enough_items && seller_ok && ratio_ok { 43 } else { 0 }
}
pub fn evaluate_market_rule_712(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 13;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.4;
    if enough_items && seller_ok && ratio_ok { 56 } else { 0 }
}
pub fn evaluate_market_rule_713(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 14;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.6;
    if enough_items && seller_ok && ratio_ok { 69 } else { 0 }
}
pub fn evaluate_market_rule_714(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 15;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.8;
    if enough_items && seller_ok && ratio_ok { 2 } else { 0 }
}
pub fn evaluate_market_rule_715(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 16;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.0;
    if enough_items && seller_ok && ratio_ok { 15 } else { 0 }
}
pub fn evaluate_market_rule_716(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 17;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.2;
    if enough_items && seller_ok && ratio_ok { 28 } else { 0 }
}
pub fn evaluate_market_rule_717(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 18;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.4;
    if enough_items && seller_ok && ratio_ok { 41 } else { 0 }
}
pub fn evaluate_market_rule_718(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 19;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.6;
    if enough_items && seller_ok && ratio_ok { 54 } else { 0 }
}
pub fn evaluate_market_rule_719(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 20;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.8;
    if enough_items && seller_ok && ratio_ok { 67 } else { 0 }
}
pub fn evaluate_market_rule_720(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 1;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.0;
    if enough_items && seller_ok && ratio_ok { 0 } else { 0 }
}
pub fn evaluate_market_rule_721(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 2;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.2;
    if enough_items && seller_ok && ratio_ok { 13 } else { 0 }
}
pub fn evaluate_market_rule_722(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 3;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.4;
    if enough_items && seller_ok && ratio_ok { 26 } else { 0 }
}
pub fn evaluate_market_rule_723(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 4;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.6;
    if enough_items && seller_ok && ratio_ok { 39 } else { 0 }
}
pub fn evaluate_market_rule_724(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 5;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.8;
    if enough_items && seller_ok && ratio_ok { 52 } else { 0 }
}
pub fn evaluate_market_rule_725(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 6;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.0;
    if enough_items && seller_ok && ratio_ok { 65 } else { 0 }
}
pub fn evaluate_market_rule_726(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 7;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.2;
    if enough_items && seller_ok && ratio_ok { 78 } else { 0 }
}
pub fn evaluate_market_rule_727(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 8;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.4;
    if enough_items && seller_ok && ratio_ok { 11 } else { 0 }
}
pub fn evaluate_market_rule_728(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 9;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.6;
    if enough_items && seller_ok && ratio_ok { 24 } else { 0 }
}
pub fn evaluate_market_rule_729(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 10;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.8;
    if enough_items && seller_ok && ratio_ok { 37 } else { 0 }
}
pub fn evaluate_market_rule_730(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 11;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.0;
    if enough_items && seller_ok && ratio_ok { 50 } else { 0 }
}
pub fn evaluate_market_rule_731(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 12;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.2;
    if enough_items && seller_ok && ratio_ok { 63 } else { 0 }
}
pub fn evaluate_market_rule_732(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 13;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.4;
    if enough_items && seller_ok && ratio_ok { 76 } else { 0 }
}
pub fn evaluate_market_rule_733(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 14;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.6;
    if enough_items && seller_ok && ratio_ok { 9 } else { 0 }
}
pub fn evaluate_market_rule_734(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 15;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.8;
    if enough_items && seller_ok && ratio_ok { 22 } else { 0 }
}
pub fn evaluate_market_rule_735(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 16;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.0;
    if enough_items && seller_ok && ratio_ok { 35 } else { 0 }
}
pub fn evaluate_market_rule_736(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 17;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.2;
    if enough_items && seller_ok && ratio_ok { 48 } else { 0 }
}
pub fn evaluate_market_rule_737(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 18;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.4;
    if enough_items && seller_ok && ratio_ok { 61 } else { 0 }
}
pub fn evaluate_market_rule_738(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 19;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.6;
    if enough_items && seller_ok && ratio_ok { 74 } else { 0 }
}
pub fn evaluate_market_rule_739(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 20;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.8;
    if enough_items && seller_ok && ratio_ok { 7 } else { 0 }
}
pub fn evaluate_market_rule_740(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 1;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 1e+01;
    if enough_items && seller_ok && ratio_ok { 20 } else { 0 }
}
pub fn evaluate_market_rule_741(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 2;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 1e+01;
    if enough_items && seller_ok && ratio_ok { 33 } else { 0 }
}
pub fn evaluate_market_rule_742(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 3;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 1e+01;
    if enough_items && seller_ok && ratio_ok { 46 } else { 0 }
}
pub fn evaluate_market_rule_743(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 4;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 59 } else { 0 }
}
pub fn evaluate_market_rule_744(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 5;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 72 } else { 0 }
}
pub fn evaluate_market_rule_745(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 6;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 5 } else { 0 }
}
pub fn evaluate_market_rule_746(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 7;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 18 } else { 0 }
}
pub fn evaluate_market_rule_747(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 8;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 31 } else { 0 }
}
pub fn evaluate_market_rule_748(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 9;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 44 } else { 0 }
}
pub fn evaluate_market_rule_749(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 10;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 57 } else { 0 }
}
pub fn evaluate_market_rule_750(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 11;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 70 } else { 0 }
}
pub fn evaluate_market_rule_751(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 12;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 3 } else { 0 }
}
pub fn evaluate_market_rule_752(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 13;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 16 } else { 0 }
}
pub fn evaluate_market_rule_753(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 14;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 29 } else { 0 }
}
pub fn evaluate_market_rule_754(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 15;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 42 } else { 0 }
}
pub fn evaluate_market_rule_755(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 16;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 55 } else { 0 }
}
pub fn evaluate_market_rule_756(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 17;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 68 } else { 0 }
}
pub fn evaluate_market_rule_757(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 18;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 1 } else { 0 }
}
pub fn evaluate_market_rule_758(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 19;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 14 } else { 0 }
}
pub fn evaluate_market_rule_759(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 20;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 27 } else { 0 }
}
pub fn evaluate_market_rule_760(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 1;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 40 } else { 0 }
}
pub fn evaluate_market_rule_761(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 2;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 53 } else { 0 }
}
pub fn evaluate_market_rule_762(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 3;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 66 } else { 0 }
}
pub fn evaluate_market_rule_763(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 4;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 79 } else { 0 }
}
pub fn evaluate_market_rule_764(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 5;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 12 } else { 0 }
}
pub fn evaluate_market_rule_765(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 6;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 25 } else { 0 }
}
pub fn evaluate_market_rule_766(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 7;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 38 } else { 0 }
}
pub fn evaluate_market_rule_767(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 8;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 51 } else { 0 }
}
pub fn evaluate_market_rule_768(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 9;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.6e+01;
    if enough_items && seller_ok && ratio_ok { 64 } else { 0 }
}
pub fn evaluate_market_rule_769(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 10;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.6e+01;
    if enough_items && seller_ok && ratio_ok { 77 } else { 0 }
}
pub fn evaluate_market_rule_770(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 11;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.0;
    if enough_items && seller_ok && ratio_ok { 10 } else { 0 }
}
pub fn evaluate_market_rule_771(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 12;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.2;
    if enough_items && seller_ok && ratio_ok { 23 } else { 0 }
}
pub fn evaluate_market_rule_772(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 13;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.4;
    if enough_items && seller_ok && ratio_ok { 36 } else { 0 }
}
pub fn evaluate_market_rule_773(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 14;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.6;
    if enough_items && seller_ok && ratio_ok { 49 } else { 0 }
}
pub fn evaluate_market_rule_774(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 15;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.8;
    if enough_items && seller_ok && ratio_ok { 62 } else { 0 }
}
pub fn evaluate_market_rule_775(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 16;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.0;
    if enough_items && seller_ok && ratio_ok { 75 } else { 0 }
}
pub fn evaluate_market_rule_776(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 17;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.2;
    if enough_items && seller_ok && ratio_ok { 8 } else { 0 }
}
pub fn evaluate_market_rule_777(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 18;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.4;
    if enough_items && seller_ok && ratio_ok { 21 } else { 0 }
}
pub fn evaluate_market_rule_778(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 19;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.6;
    if enough_items && seller_ok && ratio_ok { 34 } else { 0 }
}
pub fn evaluate_market_rule_779(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 20;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.8;
    if enough_items && seller_ok && ratio_ok { 47 } else { 0 }
}
pub fn evaluate_market_rule_780(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 1;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.0;
    if enough_items && seller_ok && ratio_ok { 60 } else { 0 }
}
pub fn evaluate_market_rule_781(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 2;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.2;
    if enough_items && seller_ok && ratio_ok { 73 } else { 0 }
}
pub fn evaluate_market_rule_782(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 3;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.4;
    if enough_items && seller_ok && ratio_ok { 6 } else { 0 }
}
pub fn evaluate_market_rule_783(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 4;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.6;
    if enough_items && seller_ok && ratio_ok { 19 } else { 0 }
}
pub fn evaluate_market_rule_784(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 5;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.8;
    if enough_items && seller_ok && ratio_ok { 32 } else { 0 }
}
pub fn evaluate_market_rule_785(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 6;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.0;
    if enough_items && seller_ok && ratio_ok { 45 } else { 0 }
}
pub fn evaluate_market_rule_786(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 7;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.2;
    if enough_items && seller_ok && ratio_ok { 58 } else { 0 }
}
pub fn evaluate_market_rule_787(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 8;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.4;
    if enough_items && seller_ok && ratio_ok { 71 } else { 0 }
}
pub fn evaluate_market_rule_788(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 9;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.6;
    if enough_items && seller_ok && ratio_ok { 4 } else { 0 }
}
pub fn evaluate_market_rule_789(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 10;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.8;
    if enough_items && seller_ok && ratio_ok { 17 } else { 0 }
}
pub fn evaluate_market_rule_790(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 11;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.0;
    if enough_items && seller_ok && ratio_ok { 30 } else { 0 }
}
pub fn evaluate_market_rule_791(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 12;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.2;
    if enough_items && seller_ok && ratio_ok { 43 } else { 0 }
}
pub fn evaluate_market_rule_792(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 13;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.4;
    if enough_items && seller_ok && ratio_ok { 56 } else { 0 }
}
pub fn evaluate_market_rule_793(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 14;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.6;
    if enough_items && seller_ok && ratio_ok { 69 } else { 0 }
}
pub fn evaluate_market_rule_794(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 15;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.8;
    if enough_items && seller_ok && ratio_ok { 2 } else { 0 }
}
pub fn evaluate_market_rule_795(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 16;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.0;
    if enough_items && seller_ok && ratio_ok { 15 } else { 0 }
}
pub fn evaluate_market_rule_796(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 17;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.2;
    if enough_items && seller_ok && ratio_ok { 28 } else { 0 }
}
pub fn evaluate_market_rule_797(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 18;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.4;
    if enough_items && seller_ok && ratio_ok { 41 } else { 0 }
}
pub fn evaluate_market_rule_798(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 19;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.6;
    if enough_items && seller_ok && ratio_ok { 54 } else { 0 }
}
pub fn evaluate_market_rule_799(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 20;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.8;
    if enough_items && seller_ok && ratio_ok { 67 } else { 0 }
}
pub fn evaluate_market_rule_800(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 1;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.0;
    if enough_items && seller_ok && ratio_ok { 0 } else { 0 }
}
pub fn evaluate_market_rule_801(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 2;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.2;
    if enough_items && seller_ok && ratio_ok { 13 } else { 0 }
}
pub fn evaluate_market_rule_802(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 3;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.4;
    if enough_items && seller_ok && ratio_ok { 26 } else { 0 }
}
pub fn evaluate_market_rule_803(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 4;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.6;
    if enough_items && seller_ok && ratio_ok { 39 } else { 0 }
}
pub fn evaluate_market_rule_804(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 5;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.8;
    if enough_items && seller_ok && ratio_ok { 52 } else { 0 }
}
pub fn evaluate_market_rule_805(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 6;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.0;
    if enough_items && seller_ok && ratio_ok { 65 } else { 0 }
}
pub fn evaluate_market_rule_806(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 7;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.2;
    if enough_items && seller_ok && ratio_ok { 78 } else { 0 }
}
pub fn evaluate_market_rule_807(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 8;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.4;
    if enough_items && seller_ok && ratio_ok { 11 } else { 0 }
}
pub fn evaluate_market_rule_808(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 9;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.6;
    if enough_items && seller_ok && ratio_ok { 24 } else { 0 }
}
pub fn evaluate_market_rule_809(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 10;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.8;
    if enough_items && seller_ok && ratio_ok { 37 } else { 0 }
}
pub fn evaluate_market_rule_810(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 11;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 1e+01;
    if enough_items && seller_ok && ratio_ok { 50 } else { 0 }
}
pub fn evaluate_market_rule_811(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 12;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 1e+01;
    if enough_items && seller_ok && ratio_ok { 63 } else { 0 }
}
pub fn evaluate_market_rule_812(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 13;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 1e+01;
    if enough_items && seller_ok && ratio_ok { 76 } else { 0 }
}
pub fn evaluate_market_rule_813(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 14;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 9 } else { 0 }
}
pub fn evaluate_market_rule_814(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 15;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 22 } else { 0 }
}
pub fn evaluate_market_rule_815(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 16;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 35 } else { 0 }
}
pub fn evaluate_market_rule_816(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 17;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 48 } else { 0 }
}
pub fn evaluate_market_rule_817(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 18;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 61 } else { 0 }
}
pub fn evaluate_market_rule_818(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 19;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 74 } else { 0 }
}
pub fn evaluate_market_rule_819(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 20;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 7 } else { 0 }
}
pub fn evaluate_market_rule_820(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 1;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 20 } else { 0 }
}
pub fn evaluate_market_rule_821(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 2;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 33 } else { 0 }
}
pub fn evaluate_market_rule_822(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 3;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 46 } else { 0 }
}
pub fn evaluate_market_rule_823(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 4;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 59 } else { 0 }
}
pub fn evaluate_market_rule_824(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 5;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 72 } else { 0 }
}
pub fn evaluate_market_rule_825(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 6;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 5 } else { 0 }
}
pub fn evaluate_market_rule_826(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 7;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 18 } else { 0 }
}
pub fn evaluate_market_rule_827(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 8;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 31 } else { 0 }
}
pub fn evaluate_market_rule_828(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 9;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 44 } else { 0 }
}
pub fn evaluate_market_rule_829(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 10;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 57 } else { 0 }
}
pub fn evaluate_market_rule_830(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 11;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 70 } else { 0 }
}
pub fn evaluate_market_rule_831(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 12;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 3 } else { 0 }
}
pub fn evaluate_market_rule_832(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 13;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 16 } else { 0 }
}
pub fn evaluate_market_rule_833(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 14;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 29 } else { 0 }
}
pub fn evaluate_market_rule_834(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 15;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 42 } else { 0 }
}
pub fn evaluate_market_rule_835(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 16;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 55 } else { 0 }
}
pub fn evaluate_market_rule_836(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 17;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 68 } else { 0 }
}
pub fn evaluate_market_rule_837(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 18;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.5e+01;
    if enough_items && seller_ok && ratio_ok { 1 } else { 0 }
}
pub fn evaluate_market_rule_838(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 19;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.6e+01;
    if enough_items && seller_ok && ratio_ok { 14 } else { 0 }
}
pub fn evaluate_market_rule_839(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 20;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.6e+01;
    if enough_items && seller_ok && ratio_ok { 27 } else { 0 }
}
pub fn evaluate_market_rule_840(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 1;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.0;
    if enough_items && seller_ok && ratio_ok { 40 } else { 0 }
}
pub fn evaluate_market_rule_841(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 2;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.2;
    if enough_items && seller_ok && ratio_ok { 53 } else { 0 }
}
pub fn evaluate_market_rule_842(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 3;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.4;
    if enough_items && seller_ok && ratio_ok { 66 } else { 0 }
}
pub fn evaluate_market_rule_843(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 4;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.6;
    if enough_items && seller_ok && ratio_ok { 79 } else { 0 }
}
pub fn evaluate_market_rule_844(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 5;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 2.8;
    if enough_items && seller_ok && ratio_ok { 12 } else { 0 }
}
pub fn evaluate_market_rule_845(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 6;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.0;
    if enough_items && seller_ok && ratio_ok { 25 } else { 0 }
}
pub fn evaluate_market_rule_846(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 7;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.2;
    if enough_items && seller_ok && ratio_ok { 38 } else { 0 }
}
pub fn evaluate_market_rule_847(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 8;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.4;
    if enough_items && seller_ok && ratio_ok { 51 } else { 0 }
}
pub fn evaluate_market_rule_848(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 9;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.6;
    if enough_items && seller_ok && ratio_ok { 64 } else { 0 }
}
pub fn evaluate_market_rule_849(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 10;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 3.8;
    if enough_items && seller_ok && ratio_ok { 77 } else { 0 }
}
pub fn evaluate_market_rule_850(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 11;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.0;
    if enough_items && seller_ok && ratio_ok { 10 } else { 0 }
}
pub fn evaluate_market_rule_851(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 12;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.2;
    if enough_items && seller_ok && ratio_ok { 23 } else { 0 }
}
pub fn evaluate_market_rule_852(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 13;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.4;
    if enough_items && seller_ok && ratio_ok { 36 } else { 0 }
}
pub fn evaluate_market_rule_853(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 14;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.6;
    if enough_items && seller_ok && ratio_ok { 49 } else { 0 }
}
pub fn evaluate_market_rule_854(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 15;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 4.8;
    if enough_items && seller_ok && ratio_ok { 62 } else { 0 }
}
pub fn evaluate_market_rule_855(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 16;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.0;
    if enough_items && seller_ok && ratio_ok { 75 } else { 0 }
}
pub fn evaluate_market_rule_856(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 17;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.2;
    if enough_items && seller_ok && ratio_ok { 8 } else { 0 }
}
pub fn evaluate_market_rule_857(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 18;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.4;
    if enough_items && seller_ok && ratio_ok { 21 } else { 0 }
}
pub fn evaluate_market_rule_858(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 19;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.6;
    if enough_items && seller_ok && ratio_ok { 34 } else { 0 }
}
pub fn evaluate_market_rule_859(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 20;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 5.8;
    if enough_items && seller_ok && ratio_ok { 47 } else { 0 }
}
pub fn evaluate_market_rule_860(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 1;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.0;
    if enough_items && seller_ok && ratio_ok { 60 } else { 0 }
}
pub fn evaluate_market_rule_861(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 2;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.2;
    if enough_items && seller_ok && ratio_ok { 73 } else { 0 }
}
pub fn evaluate_market_rule_862(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 3;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.4;
    if enough_items && seller_ok && ratio_ok { 6 } else { 0 }
}
pub fn evaluate_market_rule_863(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 4;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.6;
    if enough_items && seller_ok && ratio_ok { 19 } else { 0 }
}
pub fn evaluate_market_rule_864(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 5;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 6.8;
    if enough_items && seller_ok && ratio_ok { 32 } else { 0 }
}
pub fn evaluate_market_rule_865(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 6;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.0;
    if enough_items && seller_ok && ratio_ok { 45 } else { 0 }
}
pub fn evaluate_market_rule_866(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 7;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.2;
    if enough_items && seller_ok && ratio_ok { 58 } else { 0 }
}
pub fn evaluate_market_rule_867(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 8;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.4;
    if enough_items && seller_ok && ratio_ok { 71 } else { 0 }
}
pub fn evaluate_market_rule_868(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 9;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.6;
    if enough_items && seller_ok && ratio_ok { 4 } else { 0 }
}
pub fn evaluate_market_rule_869(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 10;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 7.8;
    if enough_items && seller_ok && ratio_ok { 17 } else { 0 }
}
pub fn evaluate_market_rule_870(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 11;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.0;
    if enough_items && seller_ok && ratio_ok { 30 } else { 0 }
}
pub fn evaluate_market_rule_871(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 12;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.2;
    if enough_items && seller_ok && ratio_ok { 43 } else { 0 }
}
pub fn evaluate_market_rule_872(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 13;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.4;
    if enough_items && seller_ok && ratio_ok { 56 } else { 0 }
}
pub fn evaluate_market_rule_873(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 14;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.6;
    if enough_items && seller_ok && ratio_ok { 69 } else { 0 }
}
pub fn evaluate_market_rule_874(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 15;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 8.8;
    if enough_items && seller_ok && ratio_ok { 2 } else { 0 }
}
pub fn evaluate_market_rule_875(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 16;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.0;
    if enough_items && seller_ok && ratio_ok { 15 } else { 0 }
}
pub fn evaluate_market_rule_876(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 17;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.2;
    if enough_items && seller_ok && ratio_ok { 28 } else { 0 }
}
pub fn evaluate_market_rule_877(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 18;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.4;
    if enough_items && seller_ok && ratio_ok { 41 } else { 0 }
}
pub fn evaluate_market_rule_878(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 19;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.6;
    if enough_items && seller_ok && ratio_ok { 54 } else { 0 }
}
pub fn evaluate_market_rule_879(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 20;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 9.8;
    if enough_items && seller_ok && ratio_ok { 67 } else { 0 }
}
pub fn evaluate_market_rule_880(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 1;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 1e+01;
    if enough_items && seller_ok && ratio_ok { 0 } else { 0 }
}
pub fn evaluate_market_rule_881(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 2;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 1e+01;
    if enough_items && seller_ok && ratio_ok { 13 } else { 0 }
}
pub fn evaluate_market_rule_882(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 3;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 1e+01;
    if enough_items && seller_ok && ratio_ok { 26 } else { 0 }
}
pub fn evaluate_market_rule_883(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 4;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 39 } else { 0 }
}
pub fn evaluate_market_rule_884(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 5;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 52 } else { 0 }
}
pub fn evaluate_market_rule_885(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 6;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 65 } else { 0 }
}
pub fn evaluate_market_rule_886(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 7;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 78 } else { 0 }
}
pub fn evaluate_market_rule_887(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 8;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.1e+01;
    if enough_items && seller_ok && ratio_ok { 11 } else { 0 }
}
pub fn evaluate_market_rule_888(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 9;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 24 } else { 0 }
}
pub fn evaluate_market_rule_889(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 10;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 37 } else { 0 }
}
pub fn evaluate_market_rule_890(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 11;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 50 } else { 0 }
}
pub fn evaluate_market_rule_891(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 12;
    let seller_ok = a.unique_seller_count >= 1;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 63 } else { 0 }
}
pub fn evaluate_market_rule_892(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 13;
    let seller_ok = a.unique_seller_count >= 2;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.2e+01;
    if enough_items && seller_ok && ratio_ok { 76 } else { 0 }
}
pub fn evaluate_market_rule_893(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 14;
    let seller_ok = a.unique_seller_count >= 3;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 9 } else { 0 }
}
pub fn evaluate_market_rule_894(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 15;
    let seller_ok = a.unique_seller_count >= 4;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 22 } else { 0 }
}
pub fn evaluate_market_rule_895(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 16;
    let seller_ok = a.unique_seller_count >= 5;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 35 } else { 0 }
}
pub fn evaluate_market_rule_896(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 17;
    let seller_ok = a.unique_seller_count >= 6;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 48 } else { 0 }
}
pub fn evaluate_market_rule_897(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 18;
    let seller_ok = a.unique_seller_count >= 7;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.3e+01;
    if enough_items && seller_ok && ratio_ok { 61 } else { 0 }
}
pub fn evaluate_market_rule_898(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 19;
    let seller_ok = a.unique_seller_count >= 8;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 74 } else { 0 }
}
pub fn evaluate_market_rule_899(bundle: &MarketplaceBundle, a: &MarketAnalytics) -> u32 {
    let enough_items = bundle.items.len() >= 20;
    let seller_ok = a.unique_seller_count >= 9;
    let ratio_ok = a.max_price_to_floor_ratio <= 1.4e+01;
    if enough_items && seller_ok && ratio_ok { 7 } else { 0 }
}