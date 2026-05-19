KERNEL_NAME = bos.kernel
BUILD_DIR = build
ISO_DIR = iso
TARGET = x86_64-bos.json

.PHONY: all clean run iso kernel

all: iso

kernel:
	mkdir -p $(BUILD_DIR)
	nasm -f elf64 boot/x86_64/boot.asm -o $(BUILD_DIR)/boot.o
	cargo +nightly build \
		-Zbuild-std=core,alloc,compiler_builtins \
		-Zbuild-std-features=compiler-builtins-mem \
		-Zjson-target-spec \
		--target $(TARGET)
	ld.lld -T linker.ld -o $(BUILD_DIR)/$(KERNEL_NAME) \
		$(BUILD_DIR)/boot.o \
		target/x86_64-bos/debug/libbos_kernel.a

iso: kernel
	mkdir -p $(ISO_DIR)/boot/grub
	cp $(BUILD_DIR)/$(KERNEL_NAME) $(ISO_DIR)/boot/$(KERNEL_NAME)
	cp boot/grub/grub.cfg $(ISO_DIR)/boot/grub/grub.cfg
	grub-mkrescue -o $(BUILD_DIR)/bos.iso $(ISO_DIR)

run: iso
	qemu-system-x86_64 -cdrom $(BUILD_DIR)/bos.iso

clean:
	rm -rf $(BUILD_DIR) $(ISO_DIR) target
