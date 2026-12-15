#include "../include/netcore.h"
#include "packet_capture.h"

#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include <stdint.h>
#include <unistd.h>
#include <arpa/inet.h>
#include <sys/socket.h>
#include <linux/if_packet.h>
#include <linux/if_ether.h>
#include <net/if_arp.h>

#define ARP_FRAME_LEN 42 /* 14 (eth) + 28 (arp) */

typedef struct {
    netcore_host_t *hosts;
    int count;
    int max;
    unsigned char my_mac[6];
} arp_capture_ctx_t;

static void mac_str_to_bytes(const char *mac_str, unsigned char out[6]) {
    unsigned int b[6] = {0};
    sscanf(mac_str, "%x:%x:%x:%x:%x:%x", &b[0], &b[1], &b[2], &b[3], &b[4], &b[5]);
    for (int i = 0; i < 6; i++) {
        out[i] = (unsigned char)b[i];
    }
}

static int parse_cidr(const char *cidr, uint32_t *network, int *prefix_len) {
    char ip_part[64];
    int prefix = 24;

    const char *slash = strchr(cidr, '/');
    if (slash) {
        size_t len = (size_t)(slash - cidr);
        if (len >= sizeof(ip_part)) {
            return -1;
        }
        memcpy(ip_part, cidr, len);
        ip_part[len] = '\0';
        prefix = atoi(slash + 1);
    } else {
        snprintf(ip_part, sizeof(ip_part), "%s", cidr);
    }

    struct in_addr addr;
    if (inet_pton(AF_INET, ip_part, &addr) != 1) {
        return -1;
    }

    uint32_t host_order_ip = ntohl(addr.s_addr);
    uint32_t mask = (prefix == 0) ? 0 : (0xFFFFFFFFu << (32 - prefix));

    *network = host_order_ip & mask;
    *prefix_len = prefix;
    return 0;
}

static int open_arp_send_socket(int ifindex) {
    int fd = socket(AF_PACKET, SOCK_RAW, htons(ETH_P_ARP));
    if (fd < 0) {
        return -1;
    }

    struct sockaddr_ll addr;
    memset(&addr, 0, sizeof(addr));
    addr.sll_family = AF_PACKET;
    addr.sll_ifindex = ifindex;
    addr.sll_protocol = htons(ETH_P_ARP);

    if (bind(fd, (struct sockaddr *)&addr, sizeof(addr)) < 0) {
        close(fd);
        return -1;
    }
    return fd;
}

static void send_arp_request(int fd, int ifindex, const unsigned char my_mac[6],
                              uint32_t my_ip_n, uint32_t target_ip_n) {
    unsigned char frame[ARP_FRAME_LEN];
    memset(frame, 0, sizeof(frame));

    /* Ethernet header */
    memset(frame + 0, 0xff, 6);                 /* dst: broadcast */
    memcpy(frame + 6, my_mac, 6);                /* src */
    frame[12] = 0x08;
    frame[13] = 0x06;                            /* ethertype: ARP */

    /* ARP header */
    frame[14] = 0x00; frame[15] = 0x01;          /* hw type: Ethernet */
    frame[16] = 0x08; frame[17] = 0x00;          /* proto type: IPv4 */
    frame[18] = 6;                               /* hw addr len */
    frame[19] = 4;                               /* proto addr len */
    frame[20] = 0x00; frame[21] = 0x01;          /* opcode: request */
    memcpy(frame + 22, my_mac, 6);               /* sender mac */
    memcpy(frame + 28, &my_ip_n, 4);             /* sender ip */
    memset(frame + 32, 0x00, 6);                 /* target mac: unknown */
    memcpy(frame + 38, &target_ip_n, 4);         /* target ip */

    struct sockaddr_ll addr;
    memset(&addr, 0, sizeof(addr));
    addr.sll_family = AF_PACKET;
    addr.sll_ifindex = ifindex;
    addr.sll_halen = 6;
    addr.sll_protocol = htons(ETH_P_ARP);
    memset(addr.sll_addr, 0xff, 6);

    sendto(fd, frame, sizeof(frame), 0, (struct sockaddr *)&addr, sizeof(addr));
}

static void on_arp_packet(unsigned char *user, const struct pcap_pkthdr *header,
                           const unsigned char *bytes) {
    arp_capture_ctx_t *ctx = (arp_capture_ctx_t *)user;
    if (ctx->count >= ctx->max) {
        return;
    }
    if (header->caplen < ARP_FRAME_LEN) {
        return;
    }

    uint16_t ethertype = (bytes[12] << 8) | bytes[13];
    if (ethertype != ETH_P_ARP) {
        return;
    }

    uint16_t opcode = (bytes[20] << 8) | bytes[21];
    if (opcode != ARPOP_REPLY) {
        return;
    }

    const unsigned char *sender_mac = bytes + 22;
    const unsigned char *sender_ip = bytes + 28;

    /* Ignore our own request echoed back by a switch, if any. */
    if (memcmp(sender_mac, ctx->my_mac, 6) == 0) {
        return;
    }

    netcore_host_t *h = &ctx->hosts[ctx->count];
    struct in_addr ip_addr;
    memcpy(&ip_addr.s_addr, sender_ip, 4);
    inet_ntop(AF_INET, &ip_addr, h->ip, sizeof(h->ip));
    snprintf(h->mac, sizeof(h->mac), "%02x:%02x:%02x:%02x:%02x:%02x",
             sender_mac[0], sender_mac[1], sender_mac[2],
             sender_mac[3], sender_mac[4], sender_mac[5]);

    /* Dedup by IP: a flaky host may answer more than once in the window. */
    for (int i = 0; i < ctx->count; i++) {
        if (strcmp(ctx->hosts[i].ip, h->ip) == 0) {
            return;
        }
    }
    ctx->count++;
}

int netcore_arp_discover(const netcore_iface_t *iface, const char *cidr,
                          netcore_host_t *out_hosts, int max_hosts, int timeout_ms) {
    if (!iface || !cidr || !out_hosts || max_hosts <= 0) {
        return -1;
    }

    uint32_t network;
    int prefix_len;
    if (parse_cidr(cidr, &network, &prefix_len) != 0) {
        return -1;
    }

    if (prefix_len < 0 || prefix_len > 32) {
        return -1;
    }
    /* uint64_t avoids UB from shifting by 32 when prefix_len == 0. */
    uint64_t host_count = (prefix_len == 0) ? (1ull << 32) : (1ull << (32 - prefix_len));
    uint32_t first = (prefix_len >= 31) ? 0 : 1;
    uint32_t last = (uint32_t)((prefix_len >= 31) ? host_count - 1 : host_count - 2);

    unsigned char my_mac[6];
    mac_str_to_bytes(iface->mac, my_mac);

    struct in_addr my_ip_addr;
    inet_pton(AF_INET, iface->ip, &my_ip_addr);

    int send_fd = open_arp_send_socket(iface->ifindex);
    if (send_fd < 0) {
        return -1;
    }

    char errbuf[PCAP_ERRBUF_SIZE];
    pcap_t *capture = netcore_pcap_open(iface->name, "arp", errbuf);
    if (!capture) {
        close(send_fd);
        return -1;
    }

    for (uint32_t offset = first; offset <= last; offset++) {
        uint32_t target_host_order = network + offset;
        uint32_t target_ip_n = htonl(target_host_order);
        send_arp_request(send_fd, iface->ifindex, my_mac, my_ip_addr.s_addr, target_ip_n);
    }

    arp_capture_ctx_t ctx = {.hosts = out_hosts, .count = 0, .max = max_hosts};
    memcpy(ctx.my_mac, my_mac, 6);
    netcore_pcap_collect(capture, timeout_ms, on_arp_packet, (unsigned char *)&ctx);

    pcap_close(capture);
    close(send_fd);

    return ctx.count;
}
