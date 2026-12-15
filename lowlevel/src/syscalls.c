#include "../include/netcore.h"
#include <sys/socket.h>
#include <netinet/in.h>
#include <unistd.h>
#include <errno.h>

int netcore_has_raw_socket_privileges(void) {
    int fd = socket(AF_INET, SOCK_RAW, IPPROTO_RAW);
    if (fd < 0) {
        return errno == EPERM ? 0 : -1;
    }
    close(fd);
    return 1;
}
