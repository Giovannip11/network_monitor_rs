#ifndef NETCORE_H
#define NETCORE_H

#define NETCORE_MAX_PORTS 16
#define NETCORE_IP_LEN 16
#define NETCORE_MAC_LEN 18
#define NETCORE_IFACE_NAME_LEN 64

typedef struct {
    char name[NETCORE_IFACE_NAME_LEN];
    char ip[NETCORE_IP_LEN];
    char mac[NETCORE_MAC_LEN];
    int prefix_len;
    int ifindex;
} netcore_iface_t;

typedef struct {
    char ip[NETCORE_IP_LEN];
    char mac[NETCORE_MAC_LEN];
} netcore_host_t;

/* interfaces.c: resolve the interface used for the default route,
 * including its own IPv4 address, netmask (as prefix length) and MAC. */
int netcore_default_interface(netcore_iface_t *out);

/* arp.c: send ARP requests for every usable host in cidr (e.g. "192.168.0.0/24")
 * on `iface`, and collect replies received within timeout_ms.
 * Returns number of hosts written to out_hosts (<= max_hosts), or -1 on error. */
int netcore_arp_discover(const netcore_iface_t *iface, const char *cidr,
                          netcore_host_t *out_hosts, int max_hosts, int timeout_ms);

/* sockets.c: raw TCP SYN scan of `ports` against a single host, using `iface`
 * as the sending interface. Writes the open ports into open_ports_out.
 * Returns number of open ports found (<= max_open_ports), or -1 on error. */
int netcore_syn_scan(const netcore_iface_t *iface, const char *target_ip,
                     const int *ports, int port_count,
                     int *open_ports_out, int max_open_ports, int timeout_ms);

/* syscalls.c */
int netcore_has_raw_socket_privileges(void);

#endif /* NETCORE_H */
