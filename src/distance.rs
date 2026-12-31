use crate::error;

pub struct ConsineSimilarity;
impl ConsineSimilarity{
    fn calculate(&mut self, A: &[f64], B: &[f64]) -> Result<f64, error::EngineError>{
        let dot_product: f64 = DotProduct::calculate(A, B)?;
        let mut result: f64 = 1.0;
        result *= dot_product;
        let m_A: f64 = A.iter().map(|a| a*a).sum::<f64>().sqrt();
        let m_B: f64 = B.iter().map(|a| a*a).sum::<f64>().sqrt();
        let denominator:f64 = (m_A * m_B);
        if denominator == 0.0 {
            return Err(error::EngineError::ZeroMagnitude);
        }
        result /= denominator;
        Ok(result)
    }
}

pub struct DotProduct;
impl DotProduct
{
    fn calculate(v1: &[f64], v2: &[f64]) -> Result<f64, error::EngineError>{
        if v1.len() != v2.len() {
            return Err(error::EngineError::DimensionMismatch(v1.len(), v2.len()));
        }
        let mut result: f64 = v1.iter()
                    .zip(v2.iter())
                    .map(|(a, b)| a*b)
                    .sum();
        Ok(result)
    }
}

pub struct L2_Distance;
impl L2_Distance{
    fn calculate(A: &mut [f64], B: &mut [f64]) -> Result<f64, error::EngineError>{
        if A.len() != B.len() {
            return Err(error::EngineError::DimensionMismatch(A.len(), B.len()));
        }
        let result:f64 = A.iter().zip(B.iter()).map(|(a, b)| (a-b).powi(2)).sum::<f64>().sqrt();
        if !result.is_finite(){
            return Err(error::EngineError::Overflow);
        }
        Ok(result)
    }
}

pub struct HammingDistance;
impl HammingDistance{
    fn calculate(A: &mut [f64], B: &mut [f64]) -> Result<usize, error::EngineError>{
        if A.len() != B.len() {
            return Err(error::EngineError::DimensionMismatch(A.len(), B.len()));
        }
        let result: usize = A.iter().zip(B.iter()).map(|(a, b)| if a==b {1} else {0}).sum();
        Ok(result)
    }
}
