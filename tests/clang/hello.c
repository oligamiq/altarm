#include <sys/syscall.h> // SYS_write, SYS_exit
#include <unistd.h>      // write, _exit

int main(void) {
  const char msg[] = "Hello, world!\n";

  // write(1, msg, sizeof(msg)-1) を syscall で直接呼び出す
  syscall(SYS_write, 1, msg, sizeof(msg) - 1);

  // exit(0) を syscall で直接呼び出す
  syscall(SYS_exit, 0);

  // ここには到達しない
  return 0;
}
