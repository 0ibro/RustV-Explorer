#ifndef RUSTV_MEMORY_POLICY_H
#define RUSTV_MEMORY_POLICY_H
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif
#define RUSTV_TAB_ACTIVE             (1u << 0)
#define RUSTV_TAB_PINNED             (1u << 1)
#define RUSTV_TAB_AUDIBLE            (1u << 2)
#define RUSTV_TAB_MEDIA_PLAYING      (1u << 3)
#define RUSTV_TAB_DOWNLOADING        (1u << 4)
#define RUSTV_TAB_HAS_UNSAVED_STATE  (1u << 5)
#define RUSTV_TAB_DEVTOOLS_ATTACHED  (1u << 6)
#define RUSTV_TAB_SHARING_DEVICE     (1u << 7)
uint8_t rustv_should_discard_tab(uint32_t flags, uint8_t free_memory_percent, uint32_t idle_seconds);
uint32_t rustv_memory_policy_abi_version(void);
#ifdef __cplusplus
}
#endif
#endif
