// A Vulkan driver that is Mesa's lavapipe in everything but one: it leaves out whatever is to be drawn or computed, and counts it.
// So a computer without a graphics card runs the game at full speed, and what a frame takes is the game's own work.
// scripts/processor_time.sh builds and uses it.
#include <dlfcn.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

typedef void (*Function)(void);
typedef Function (*Lookup)(void *, const char *);

static Lookup of_instance, of_physical, of_device;
static int (*negotiate)(uint32_t *);
static long left_out;

static void leave_out(void) { __atomic_add_fetch(&left_out, 1, __ATOMIC_RELAXED); }

__attribute__((constructor)) static void begin(void) {
  void *mesa = dlopen("libvulkan_lvp.so", RTLD_NOW | RTLD_LOCAL);
  if (!mesa) return;
  of_instance = (Lookup)dlsym(mesa, "vk_icdGetInstanceProcAddr");
  of_physical = (Lookup)dlsym(mesa, "vk_icdGetPhysicalDeviceProcAddr");
  negotiate = (int (*)(uint32_t *))dlsym(mesa, "vk_icdNegotiateLoaderICDInterfaceVersion");
}

__attribute__((destructor)) static void end(void) { fprintf(stderr, "no_draw: %ld draws\n", left_out); }

static Function or_not(const char *name, Function function) {
  int draws = !strncmp(name, "vkCmdDraw", 9) || !strncmp(name, "vkCmdDispatch", 13);
  return function && draws ? leave_out : function;
}

static Function device_function(void *device, const char *name) { return or_not(name, of_device(device, name)); }

Function vk_icdGetInstanceProcAddr(void *instance, const char *name) {
  Function function = of_instance ? of_instance(instance, name) : 0;
  if (function && !strcmp(name, "vkGetDeviceProcAddr")) {
    of_device = (Lookup)function;
    return (Function)device_function;
  }
  return or_not(name, function);
}

Function vk_icdGetPhysicalDeviceProcAddr(void *instance, const char *name) {
  return of_physical ? of_physical(instance, name) : 0;
}

// VK_ERROR_INCOMPATIBLE_DRIVER if Mesa's isn't there.
int vk_icdNegotiateLoaderICDInterfaceVersion(uint32_t *version) { return negotiate ? negotiate(version) : -9; }
