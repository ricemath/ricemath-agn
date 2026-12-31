package agn

import (
    "math"
    "testing"
)

func TestProfileOverflowIsAnError(t *testing.T) {
    _, err := ProfileVelocities([]float64{-271.3,13.7,math.MaxFloat64}, []float64{0.137,0,0.713})
    if err == nil { t.Fatal("collapsed profile accepted") }
    _, err = GaussianSumVelocities([]GaussianComponent{{Flux:2.713,VelocityKmS:math.MaxFloat64,SigmaKmS:271.3}})
    if err == nil { t.Fatal("collapsed Gaussian accepted") }
}
