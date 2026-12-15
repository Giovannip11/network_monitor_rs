#include "packet_capture.h"
#include <time.h>

pcap_t *netcore_pcap_open(const char *iface, const char *filter, char *errbuf) {
    /* promisc=1 so ARP replies to other hosts on a hub/mirrored segment are
     * still visible; read timeout is small so pcap_dispatch never blocks
     * past the caller's own deadline. */
    pcap_t *handle = pcap_open_live(iface, 65536, 1, 50, errbuf);
    if (!handle) {
        return NULL;
    }

    if (filter && filter[0] != '\0') {
        struct bpf_program prog;
        if (pcap_compile(handle, &prog, filter, 1, PCAP_NETMASK_UNKNOWN) == 0) {
            pcap_setfilter(handle, &prog);
            pcap_freecode(&prog);
        }
    }

    return handle;
}

static long now_ms(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return ts.tv_sec * 1000L + ts.tv_nsec / 1000000L;
}

void netcore_pcap_collect(pcap_t *handle, int timeout_ms, pcap_handler callback,
                           unsigned char *user) {
    long start = now_ms();
    while (now_ms() - start < timeout_ms) {
        pcap_dispatch(handle, 32, callback, user);
    }
}
