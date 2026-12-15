#ifndef NETCORE_PACKET_CAPTURE_H
#define NETCORE_PACKET_CAPTURE_H

#include <pcap.h>

/* Opens a live capture on `iface` with an optional BPF `filter` applied.
 * Returns NULL and fills errbuf (PCAP_ERRBUF_SIZE) on failure. */
pcap_t *netcore_pcap_open(const char *iface, const char *filter, char *errbuf);

/* Drains available packets into `callback` for up to timeout_ms, in small
 * batches, so callers can enforce an overall deadline across many sends. */
void netcore_pcap_collect(pcap_t *handle, int timeout_ms, pcap_handler callback,
                           unsigned char *user);

#endif /* NETCORE_PACKET_CAPTURE_H */
