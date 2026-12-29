//! DXGI can expose a physical adapter and an indirect display path backed
//! by that same GPU. A LUID identifies a path, not necessarily a renderer.
use windows::{
    Wdk::Graphics::Direct3D::{
        D3DKMT_CLOSEADAPTER, D3DKMT_OPENADAPTERFROMLUID, D3DKMT_QUERYADAPTERINFO,
        D3DKMTCloseAdapter, D3DKMTOpenAdapterFromLuid, D3DKMTQueryAdapterInfo,
        KMTQAITYPE_ADAPTERGUID, KMTQAITYPE_ADAPTERGUID_RENDER,
    },
    Win32::Foundation::LUID,
    core::GUID,
};

#[derive(Clone, Copy)]
pub(super) struct Path {
    luid: i64,
    renderer: Option<GUID>,
    direct: bool,
}

impl Path {
    pub(super) fn new(luid: LUID) -> Self {
        let mut open = D3DKMT_OPENADAPTERFROMLUID {
            AdapterLuid: luid,
            ..Default::default()
        };
        let mut path = Self {
            luid: (i64::from(luid.HighPart) << 32) | i64::from(luid.LowPart),
            renderer: None,
            direct: false,
        };
        // SAFETY: all three calls are synchronous. The handle stays open
        // through both GUID queries and is closed exactly once on success.
        if unsafe { D3DKMTOpenAdapterFromLuid(&mut open) }.is_err() {
            return path;
        }
        let query = |kind| {
            let mut guid = GUID::zeroed();
            let mut info = D3DKMT_QUERYADAPTERINFO {
                hAdapter: open.hAdapter,
                Type: kind,
                pPrivateDriverData: std::ptr::from_mut(&mut guid).cast(),
                PrivateDriverDataSize: std::mem::size_of_val(&guid) as u32,
            };
            // SAFETY: both adapter GUID queries write a GUID into this buffer.
            let result = unsafe { D3DKMTQueryAdapterInfo(&mut info) };
            (result.is_ok() && guid != GUID::zeroed()).then_some(guid)
        };
        path.renderer = query(KMTQAITYPE_ADAPTERGUID_RENDER);
        path.direct = path.renderer.is_some() && path.renderer == query(KMTQAITYPE_ADAPTERGUID);
        // SAFETY: this handle was acquired above and is not used again.
        let _ = unsafe {
            D3DKMTCloseAdapter(&D3DKMT_CLOSEADAPTER {
                hAdapter: open.hAdapter,
            })
        };
        path
    }

    fn same_device(self, other: Self) -> bool {
        self.luid == other.luid || (self.renderer.is_some() && self.renderer == other.renderer)
    }
}

/// Keep the original GPU order even if the direct path was enumerated last.
/// A failed driver query never merges two adapters based on their name or SKU.
pub(super) fn distinct<T>(paths: Vec<(Path, T)>, preferred: Option<i64>) -> Vec<T> {
    let requested = preferred.and_then(|id| paths.iter().find(|p| p.0.luid == id).map(|p| p.0));
    let mut unique: Vec<(Path, T)> = Vec::new();
    for (path, device) in paths {
        if let Some(entry) = unique.iter_mut().find(|p| p.0.same_device(path)) {
            if path.direct && !entry.0.direct {
                *entry = (path, device);
            }
        } else {
            unique.push((path, device));
        }
    }
    if let Some(requested) = requested {
        unique.sort_by_key(|(path, _)| !path.same_device(requested));
    }
    unique.into_iter().map(|(_, device)| device).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path(luid: i64, renderer: Option<u128>, direct: bool) -> (Path, i64) {
        (
            Path {
                luid,
                renderer: renderer.map(GUID::from_u128),
                direct,
            },
            luid,
        )
    }

    #[test]
    fn indirect_display_and_direct_path_share_one_choice_in_either_order() {
        let alias = path(1, Some(15), false);
        let gpu = path(2, Some(15), true);
        for paths in [vec![alias, gpu], vec![gpu, alias]] {
            assert_eq!(distinct(paths, None), [2]);
        }
    }

    #[test]
    fn old_alias_selects_the_right_physical_card_among_identical_models() {
        let paths = vec![
            path(1, Some(1), true),
            path(2, Some(2), false),
            path(3, Some(2), true),
        ];
        assert_eq!(distinct(paths, Some(2)), [3, 1]);
    }

    #[test]
    fn missing_ids_only_deduplicate_exact_luids() {
        let paths = vec![
            path(1, None, false),
            path(2, None, false),
            path(1, None, false),
        ];
        assert_eq!(distinct(paths, None), [1, 2]);
    }
}
