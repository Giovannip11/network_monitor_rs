#include "../include/netcore.h"
#include "packet_capture.h"

#include <string.h>
#include <stdint.h>
#include <stdlib.h>
#include <unistd.h>
#include <arpa/inet.h>
#include <sys/socket.h>
#include <netinet/in.h>

#define IP_HEADER_LEN 20
#define TCP_HEADER_LEN 20
#define SRC_PORT 54321

typedef struct {
    int requested_ports[NETCORE_MAX_PORTS];
    int requested_count;
    int found_ports[NETCORE_MAX_PORTS];
    int found_count;
    int max_found;
} syn_capture_ctx_t;

static uint16_t checksum16(const void *data, size_t len) {
    const uint16_t *buf = (const uint16_t *)data;
    uint32_t sum = 0;

    while (len > 1) {
        sum += *buf++;
        len -= 2;
    }
    if (len == 1) {
        sum += *(const uint8_t *)buf;
    }

    while (sum >> 16) {
        sum = (sum & 0xFFFF) + (sum >> 16);
    }
    return (uint16_t)(~sum);
}

static void build_syn_packet(unsigned char *packet, uint32_t src_ip_n, uint32_t dst_ip_n,
                              uint16_t dst_port) {
    unsigned char *ip_hdr = packet;
    unsigned char *tcp_hdr = packet + IP_HEADER_LEN;
    uint16_t total_len = IP_HEADER_LEN + TCP_HEADER_LEN;

    ip_hdr[0] = 0x45;
    ip_hdr[1] = 0x00;
    ip_hdr[2] = (total_len >> 8) & 0xFF;
    ip_hdr[3] = total_len & 0xFF;
    ip_hdr[4] = 0x00; ip_hdr[5] = 0x00; /* identification */
    ip_hdr[6] = 0x40; ip_hdr[7] = 0x00; /* don't fragment */
    ip_hdr[8] = 64;                     /* TTL */
    ip_hdr[9] = IPPROTO_TCP;
    ip_hdr[10] = 0x00; ip_hdr[11] = 0x00; /* checksum, filled below */
    memcpy(ip_hdr + 12, &src_ip_n, 4);
    memcpy(ip_hdr + 16, &dst_ip_n, 4);

    uint16_t ip_csum = checksum16(ip_hdr, IP_HEADER_LEN);
    ip_hdr[10] = ip_csum & 0xFF;
    ip_hdr[11] = (ip_csum >> 8) & 0xFF;

    uint16_t src_port_n = htons(SRC_PORT);
    uint16_t dst_port_n = htons(dst_port);
    memcpy(tcp_hdr + 0, &src_port_n, 2);
    memcpy(tcp_hdr + 2, &dst_port_n, 2);
    memset(tcp_hdr + 4, 0x00, 4);  /* seq */
    memset(tcp_hdr + 8, 0x00, 4);  /* ack */
    tcp_hdr[12] = 0x50;            /* data offset = 5 words */
    tcp_hdr[13] = 0x02;            /* flags: SYN */
    tcp_hdr[14] = 0xFF; tcp_hdr[15] = 0xFF; /* window */
    tcp_hdr[16] = 0x00; tcp_hdr[17] = 0x00; /* checksum, filled below */
    tcp_hdr[18] = 0x00; tcp_hdr[19] = 0x00; /* urgent pointer */

    unsigned char pseudo_and_tcp[12 + TCP_HEADER_LEN];
    memcpy(pseudo_and_tcp + 0, &src_ip_n, 4);
    memcpy(pseudo_and_tcp + 4, &dst_ip_n, 4);
    pseudo_and_tcp[8] = 0;
    pseudo_and_tcp[9] = IPPROTO_TCP;
    uint16_t tcp_len_n = htons(TCP_HEADER_LEN);
    memcpy(pseudo_and_tcp + 10, &tcp_len_n, 2);
    memcpy(pseudo_and_tcp + 12, tcp_hdr, TCP_HEADER_LEN);

    uint16_t tcp_csum = checksum16(pseudo_and_tcp, sizeof(pseudo_and_tcp));
    tcp_hdr[16] = tcp_csum & 0xFF;
    tcp_hdr[17] = (tcp_csum >> 8) & 0xFF;
}

static void on_tcp_packet(unsigned char *user, const struct pcap_pkthdr *header,
                           const unsigned char *bytes) {
    syn_capture_ctx_t *ctx = (syn_capture_ctx_t *)user;
    if (ctx->found_count >= ctx->max_found) {
        return;
    }

    /* Ethernet (14) + IP (>=20, variable via IHL) */
    if (header->caplen < 14 + IP_HEADER_LEN + TCP_HEADER_LEN) {
        return;
    }
    const unsigned char *ip_hdr = bytes + 14;
    int ip_header_len = (ip_hdr[0] & 0x0F) * 4;
    if (ip_hdr[9] != IPPROTO_TCP) {
        return;
    }

    const unsigned char *tcp_hdr = ip_hdr + ip_header_len;
    uint16_t src_port = (tcp_hdr[0] << 8) | tcp_hdr[1];
    unsigned char flags = tcp_hdr[13];

    const unsigned char SYN = 0x02;
    const unsigned char ACK = 0x10;
    if ((flags & (SYN | ACK)) != (SYN | ACK)) {
        return; /* not a SYN-ACK: closed/filtered or unrelated segment */
    }

    for (int i = 0; i < ctx->requested_count; i++) {
        if (ctx->requested_ports[i] == src_port) {
            for (int j = 0; j < ctx->found_count; j++) {
                if (ctx->found_ports[j] == src_port) {
                    return; /* already recorded */
                }
            }
            ctx->found_ports[ctx->found_count++] = src_port;
            return;
        }
    }
}

int netcore_syn_scan(const netcore_iface_t *iface, const char *target_ip,
                     const int *ports, int port_count,
                     int *open_ports_out, int max_open_ports, int timeout_ms) {
    if (!iface || !target_ip || !ports || port_count <= 0 || !open_ports_out) {
        return -1;
    }

    struct in_addr src_addr, dst_addr;
    if (inet_pton(AF_INET, iface->ip, &src_addr) != 1) {
        return -1;
    }
    if (inet_pton(AF_INET, target_ip, &dst_addr) != 1) {
        return -1;
    }

    int send_fd = socket(AF_INET, SOCK_RAW, IPPROTO_TCP);
    if (send_fd < 0) {
        return -1;
    }
    int on = 1;
    if (setsockopt(send_fd, IPPROTO_IP, IP_HDRINCL, &on, sizeof(on)) < 0) {
        close(send_fd);
        return -1;
    }

    char filter[128];
    snprintf(filter, sizeof(filter), "tcp and src host %s", target_ip);

    char errbuf[PCAP_ERRBUF_SIZE];
    pcap_t *capture = netcore_pcap_open(iface->name, filter, errbuf);
    if (!capture) {
        close(send_fd);
        return -1;
    }

    for (int i = 0; i < port_count; i++) {
        unsigned char packet[IP_HEADER_LEN + TCP_HEADER_LEN];
        build_syn_packet(packet, src_addr.s_addr, dst_addr.s_addr, (uint16_t)ports[i]);

        struct sockaddr_in dst;
        memset(&dst, 0, sizeof(dst));
        dst.sin_family = AF_INET;
        dst.sin_addr = dst_addr;

        sendto(send_fd, packet, sizeof(packet), 0, (struct sockaddr *)&dst, sizeof(dst));
    }

    syn_capture_ctx_t ctx;
    memset(&ctx, 0, sizeof(ctx));
    for (int i = 0; i < port_count && i < NETCORE_MAX_PORTS; i++) {
        ctx.requested_ports[i] = ports[i];
    }
    ctx.requested_count = port_count < NETCORE_MAX_PORTS ? port_count : NETCORE_MAX_PORTS;
    ctx.max_found = max_open_ports < NETCORE_MAX_PORTS ? max_open_ports : NETCORE_MAX_PORTS;

    netcore_pcap_collect(capture, timeout_ms, on_tcp_packet, (unsigned char *)&ctx);

    pcap_close(capture);
    close(send_fd);

    int n = ctx.found_count < max_open_ports ? ctx.found_count : max_open_ports;
    memcpy(open_ports_out, ctx.found_ports, (size_t)n * sizeof(int));
    return n;
}
