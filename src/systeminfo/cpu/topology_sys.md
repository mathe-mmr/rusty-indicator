# Introduction
This document aims to explain what is going on in topology.rs, and component updating... also aims to explain for intel and AMD. So let's get into it!
Also important info: 
- An logical cpu = thread. So each thread is basically a new cpu.s
## Components
sysinfo crate returns temperature using an component struct, if you want to understand that, go to the sysinfo docs.rs, we will not explain here!
But what my program does is it gets the label() of the component, and compares it against the known label belonging to the cpu temperature, but that changes between intel
and AMD, so i'll try to explain how each works here:

### Intel
Intel chips unaminously expose their temps via the coretemp driver, except for maybe servers, but if you are on a server you are likely not using this program but rather graphana or some shi
```console
coretemp-isa-0000
Adapter: ISA adapter
Package id 0:
  temp1_input: 42.000
  temp1_max: 84.000
  temp1_crit: 100.000
  temp1_crit_alarm: 0.000
Core 0:
  temp2_input: 39.000
  temp2_max: 84.000
  temp2_crit: 100.000
  temp2_crit_alarm: 0.000
Core 1:
  temp3_input: 40.000
  temp3_max: 84.000
  temp3_crit: 100.000
  temp3_crit_alarm: 0.000
Core 2:
  temp4_input: 39.000
  temp4_max: 84.000
  temp4_crit: 100.000
  temp4_crit_alarm: 0.000
Core 3:
  temp5_input: 38.000
  temp5_max: 84.000
  temp5_crit: 100.000
  temp5_crit_alarm: 0.000
Core 4:
  temp6_input: 38.000
  temp6_max: 84.000
  temp6_crit: 100.000
  temp6_crit_alarm: 0.000
Core 5:
  temp7_input: 38.000
  temp7_max: 84.000
  temp7_crit: 100.000
  temp7_crit_alarm: 0.000
```
Intel CPUs report their temps via the `coretemp` driver, and gives per-core temperature, this is incredible for us! Because it allows a fine look inside the temperature of each thread.
Speaking on that, it's no longer 2010. CPU cores no longer have one thread per core, but rather do hyperthreading and feature many threads per core! So, how do we map the temperature of each thread to the core? Well, Linux exposes a topology function, which we will get into after explaining AMD.
Also,  `package id {}` is for the whole PHYSICAL CPU, to be more specific, for the socket. So servers will have two of them, but let's pretend they dont exist, ok?

With these info considered, the way we would implement temperature for the CPU for Intel would be: 
- The general temperature should be the `package id {}`
- The temperature for each cpu will be done by matching the LOGICAL CPU to the core, and assigning the core temperature to that.

### AMD
Amd can expose the cpu temperature thru one of two drivers: `k10temp`and `zenpower`. They both work the same for our purposes, well... `zenpower` provides some more stuff for power users, but the cpu temperature works alll the same for our purposes!!!
```console
k10temp-pci-00c3
Adapter: PCI adapter
Tctl:
  temp1_input: 46.000
Tccd1:
  temp3_input: 37.500
Tccd2:
  temp4_input: 33.500
```
"Wow what? Just two temp sensors?" Yup. And they're different, but so, what's happening?

Well... we gotta understand how AMD architecture works compared to Intel.

So, basically, what happens is that AMD is a very early adoptor of multi-die cpus, I will not explain what does this mean in much detail, all we need to know is that a die is what holds the cores, and AMD is an early adoptor of multi die architecture, wherein the cores are split across a few dies, and as such, the threads too! So, basically, to sum it up, `tccd1` and `tccd2` are reporting number for die 1 and die 2, respectfully. This will require separate logic for intel or amd. Also, there's `tctl`, but that's for fan control.

So the logic for AMD will be:
- The general cpu temperature will have to be the average of all dies.
- The temperature for each logical cpu will be done by matching the thread to it's die, and assigning the die temperature to the logical cpu.

### Other CPUs
Unfortunately I can't get easy access to other CPUs for now, but this will get ARM support in the future! Yay :D



## CPU topology
So, in the previous chapter, we saw that Intel gives you a per core temperature monitor, and amd gives you a per die temperature monitor, but how do you map that to your logical CPUs? Well, Linux offers you a thing for just that!

Let's go to the /sysfs, because of course, that's where the info on your cpu is gonna be:

```console
/sys/devices/system/cpu
❯ ls
drwxr-xr-x    - root 21 dez 11:55  cpu0
drwxr-xr-x    - root 21 dez 11:55  cpu1
drwxr-xr-x    - root 21 dez 11:55  cpu2
drwxr-xr-x    - root 21 dez 11:55  cpu3
drwxr-xr-x    - root 21 dez 11:55  cpu4
drwxr-xr-x    - root 21 dez 11:55  cpu5
drwxr-xr-x    - root 21 dez 11:55  cpu6
drwxr-xr-x    - root 21 dez 11:55  cpu7
drwxr-xr-x    - root 21 dez 11:55  cpu8
drwxr-xr-x    - root 21 dez 11:55  cpu9
drwxr-xr-x    - root 21 dez 11:55  cpu10
drwxr-xr-x    - root 21 dez 11:55  cpu11

```
This is what /sys/devices/system/cpu looks like, but... that's not what we care
Also, I DID exclude some other parts because we dont gaf about them
Also, I have 12 threads, very important.

```console
/sys/devices/system/cpu/cpu0
❯ ls
drwxr-xr-x    - root 21 dez 12:15  acpi_cppc
drwxr-xr-x    - root 21 dez 12:09  cache
lrwxrwxrwx    - root 21 dez 12:05  cpufreq -> ../cpufreq/policy0
drwxr-xr-x    - root 21 dez 12:16  cpuidle
lrwxrwxrwx    - root 21 dez 12:15  driver -> ../../../../bus/cpu/drivers/processor
lrwxrwxrwx    - root 21 dez 12:15  firmware_node -> ../../../LNXSYSTM:00/LNXSYBUS:00/LNXCPU:00
drwxr-xr-x    - root 21 dez 12:16  hotplug
drwxr-xr-x    - root 21 dez 12:16  microcode
lrwxrwxrwx    - root 21 dez 12:15  node0 -> ../../node/node0
drwxr-xr-x    - root 21 dez 12:16  power
lrwxrwxrwx    - root 21 dez 12:16  subsystem -> ../../../../bus/cpu
drwxr-xr-x    - root 21 dez 12:16  thermal_throttle
drwxr-xr-x    - root 21 dez 12:09  topology
.r--r--r-- 4,1k root 21 dez 12:09 󰡯 cpu_capacity
.r-------- 4,1k root 21 dez 12:16 󰡯 crash_notes
.r-------- 4,1k root 21 dez 12:16 󰡯 crash_notes_size
.rw-r--r-- 4,1k root 21 dez 12:16 󰡯 uevent
```
This is what the typical cpu folder looks like, but common, you didnt come here for that, did you?

```console
/sys/devices/system/cpu/cpu0/topology/
├── cluster_cpus
├── cluster_cpus_list
├── cluster_id
├── core_cpus 
├── core_cpus_list
├── core_id
├── core_siblings
├── core_siblings_list
├── die_cpus
├── die_cpus_list
├── die_id
├── package_cpus
├── package_cpus_list
├── physical_package_id
├── thread_siblings
└── thread_siblings_list

```
So, this is the key to mapping the logical cpu to the temperature sensors, I'll explain what each file that matters does:

### Intel
`core_id` - This says what core the logical cpu lives in, and it's essential for our purposes in the case of intel devices.
`core_siblings` - This says what other logical cpu's share the same core as this logical cpu. THIS IS IN HEX BITMASK FORMAT
`core_siblings_list` - Same thing as above, but in human-readable numerical format

### Amd 
`die_id`- This says what CCD this logical CPU lives in, or in the case of Intel, the compute tile, THIS IS ESSENTIAL for AMD. 
`die_cpus` - Says what other logical CPU's also live in this die
`die_cpus_list` - Human readable format of above.


## Strategy

So, with that in mind, the strategy should be iterating over `/sys/devices/system/cpu/cpu<n>`, reading the topology, and for AMD, making an grid with the die as the major axis, and the logical cpu in the minor axis. Or for Intel, the cores in the major axis and logical cpus in the minor axis