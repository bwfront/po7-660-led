// SPDX-License-Identifier: GPL-2.0-or-later
/*
 * RGB get/set protocol based on the PO7-640 Linux Control Center
 * by arn-c0de, and verified on the PO7-660 with BIOS 1.09.
 */
#include <linux/acpi.h>
#include <linux/dmi.h>
#if __has_include(<linux/hex.h>)
#include <linux/hex.h>
#endif
#include <linux/hwmon-sysfs.h>
#include <linux/module.h>
#include <linux/mutex.h>
#include <linux/slab.h>
#include <linux/wmi.h>

#define ACER_GAMING_GUID "7A4DDFE7-5B5D-40B4-8595-4408E0CC7F56"
#define SET_RGB 7
#define GET_RGB 8

static DEFINE_MUTEX(rgb_lock);

static int rgb_call(struct device *dev, u32 method, u8 *request, size_t size,
		    u8 *rgb)
{
	struct acpi_buffer input = { size, request };
	struct acpi_buffer output = { ACPI_ALLOCATE_BUFFER, NULL };
	union acpi_object *result;
	acpi_status status;
	int ret;

	mutex_lock(&rgb_lock);
	status = wmidev_evaluate_method(to_wmi_device(dev), 0, method,
					&input, &output);
	mutex_unlock(&rgb_lock);

	result = output.pointer;
	if (ACPI_FAILURE(status)) {
		ret = -EIO;
	} else if (!result || result->type != ACPI_TYPE_BUFFER ||
		   result->buffer.length < (rgb ? 8 : 4) ||
		   !result->buffer.pointer) {
		ret = -EPROTO;
	} else if (result->buffer.pointer[0]) {
		ret = -EIO;
	} else {
		if (rgb)
			memcpy(rgb, result->buffer.pointer + 1, 3);
		ret = 0;
	}
	kfree(output.pointer);
	return ret;
}

static ssize_t zone_show(struct device *dev, struct device_attribute *attr,
			 char *buf)
{
	u8 request[4] = { BIT(to_sensor_dev_attr(attr)->index) };
	u8 rgb[3];
	int ret = rgb_call(dev, GET_RGB, request, sizeof(request), rgb);

	if (ret)
		return ret;
	return sysfs_emit(buf, "%02x%02x%02x\n", rgb[0], rgb[1], rgb[2]);
}

static ssize_t zone_store(struct device *dev, struct device_attribute *attr,
			  const char *buf, size_t count)
{
	u8 request[8] = { BIT(to_sensor_dev_attr(attr)->index) };
	int ret;

	if (count != 6 && (count != 7 || buf[6] != '\n'))
		return -EINVAL;
	if (hex2bin(request + 2, buf, 3))
		return -EINVAL;
	ret = rgb_call(dev, SET_RGB, request, sizeof(request), NULL);
	if (ret)
		return ret;
	return count;
}

static SENSOR_DEVICE_ATTR(zone1, 0644, zone_show, zone_store, 0);
static SENSOR_DEVICE_ATTR(zone2, 0644, zone_show, zone_store, 1);
static SENSOR_DEVICE_ATTR(zone3, 0644, zone_show, zone_store, 2);
static SENSOR_DEVICE_ATTR(zone4, 0644, zone_show, zone_store, 3);
static SENSOR_DEVICE_ATTR(zone5, 0644, zone_show, zone_store, 4);

static struct attribute *po7_led_attrs[] = {
	&sensor_dev_attr_zone1.dev_attr.attr,
	&sensor_dev_attr_zone2.dev_attr.attr,
	&sensor_dev_attr_zone3.dev_attr.attr,
	&sensor_dev_attr_zone4.dev_attr.attr,
	&sensor_dev_attr_zone5.dev_attr.attr,
	NULL,
};
ATTRIBUTE_GROUPS(po7_led);

static const struct dmi_system_id po7_models[] = {
	{ .matches = {
		DMI_EXACT_MATCH(DMI_SYS_VENDOR, "Acer"),
		DMI_EXACT_MATCH(DMI_PRODUCT_NAME, "Predator PO7-660"),
	} },
	{}
};

static int po7_probe(struct wmi_device *wdev, const void *context)
{
	return dmi_check_system(po7_models) ? 0 : -ENODEV;
}

static const struct wmi_device_id po7_wmi_ids[] = {
	{ ACER_GAMING_GUID },
	{}
};
MODULE_DEVICE_TABLE(wmi, po7_wmi_ids);

static struct wmi_driver po7_driver = {
	.driver = {
		.name = "po7_660_led",
		.dev_groups = po7_led_groups,
	},
	.id_table = po7_wmi_ids,
	.probe = po7_probe,
};
module_wmi_driver(po7_driver);

MODULE_DESCRIPTION("Acer Predator PO7-660 RGB zone control");
MODULE_LICENSE("GPL");
