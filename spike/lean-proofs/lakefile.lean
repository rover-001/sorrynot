import Lake
open Lake DSL

package «spike_proofs» where
  leanOptions := #[⟨`weak.linter.dupNamespace, false⟩]

require aeneas from "../../.tools/aeneas/backends/lean"

@[default_target]
lean_lib «CheckedAverageModel» where
  srcDir := "../checked-average/lean"
  roots := #[`«Checked-average»]

@[default_target]
lean_lib «BinarySearchModel» where
  srcDir := "../binary-search/lean"
  roots := #[`«Binary-search»]

@[default_target]
lean_lib «VarintModel» where
  srcDir := "../varint/lean"
  roots := #[`Varint]

@[default_target]
lean_lib «RingBufferModel» where
  srcDir := "../ring-buffer/lean"
  roots := #[`«Ring-buffer»]

@[default_target]
lean_lib «TokenBucketModel» where
  srcDir := "../token-bucket/lean"
  roots := #[`«Token-bucket»]

@[default_target]
lean_lib «Suite45Model» where
  srcDir := "../suite-45/lean"
  roots := #[`«Suite-45»]

@[default_target]
lean_lib «PngDimensionsModel» where
  srcDir := "../../benchmarks/real-projects/anarc-png-dimensions-pure/lean"
  roots := #[`«Anarc-png-dimensions-pure»]

@[default_target]
lean_lib «Spike» where
  roots := #[`Spike.CheckedAverage, `Spike.BinarySearch, `Spike.Varint, `Spike.RingBuffer, `Spike.TokenBucket, `Spike.Suite45, `Spike.PngDimensions]
