// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 ddavef/KinteLiX bronze-monkey

use crate::codec::Result;
use crate::codec::bm_stream::BMStream;
use crate::codec::externals::registry;
pub(crate) use crate::codec::messages::touch::Touch;
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct TouchSet {
    pub touches: Vec<Touch>,
}

impl TouchSet {
    pub const CLASS_ID: u32 = registry::BM_CLASS_ID_TOUCH_SET;

    pub fn read_from<B: AsRef<[u8]>>(input: &mut BMStream<B>) -> Result<Self> {
        let count = input.read_int()?;
        if count < 0 {
            return Err("negative touch count".into());
        }
        let mut touches = Vec::with_capacity((count as usize).min(32));
        for _ in 0..count {
            touches.push(Touch::read_from(input)?);
        }
        Ok(Self { touches })
    }

    /// Serializes touches by ascending order.
    /// Avoids heap allocations when there are 16 or fewer touches.
    /// Otherwise falls back to heap allocation.
    pub fn write_to(&self, out: &mut BMStream<Vec<u8>>) -> Result<()> {
        out.write_int(self.touches.len() as i32)?;
        if self.touches.is_empty() {
            return Ok(());
        }
        if self.touches.len() <= 16 {
            let mut stack_refs: [&Touch; 16] = [&self.touches[0]; 16];
            for (i, touch) in self.touches.iter().enumerate() {
                stack_refs[i] = touch;
            }
            let slice = &mut stack_refs[..self.touches.len()];
            slice.sort_unstable_by_key(|t| t.id);
            for touch in slice {
                touch.write_to(out)?;
            }
        } else {
            let mut refs: Vec<&Touch> = self.touches.iter().collect();
            refs.sort_unstable_by_key(|t| t.id);
            for touch in refs {
                touch.write_to(out)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_count_the_message_cannot_hold_is_refused_before_memory_is_set_aside() {
        for count in [i32::MAX, 1_000_000, 1, -1, i32::MIN] {
            let bytes = count.to_le_bytes();
            assert!(
                TouchSet::read_from(&mut BMStream::view(&bytes)).is_err(),
                "a set claiming {count} touches and holding none was taken"
            );
        }
    }
}
