#include <stdio.h>
#include <stdbool.h>
#include "freertos/FreeRTOS.h"
#include "freertos/task.h"
#include "driver/gpio.h"
#include "esp_chip_info.h"
#include "esp_heap_caps.h"
#include "esp_timer.h"

#ifndef CONFIG_BLINK_GPIO
#define CONFIG_BLINK_GPIO 8
#endif

static const char *chip_name(esp_chip_model_t model)
{
    switch (model) {
    case CHIP_ESP32:   return "esp32";
    case CHIP_ESP32S2: return "esp32-s2";
    case CHIP_ESP32S3: return "esp32-s3";
    case CHIP_ESP32C2: return "esp32-c2";
    case CHIP_ESP32C3: return "esp32-c3";
    case CHIP_ESP32C5: return "esp32-c5";
    case CHIP_ESP32C6: return "esp32-c6";
    case CHIP_ESP32C61: return "esp32-c61";
    case CHIP_ESP32H2: return "esp32-h2";
    case CHIP_ESP32P4: return "esp32-p4";
    default:           return "esp32-other";
    }
}

void app_main(void)
{
    esp_chip_info_t info;
    esp_chip_info(&info);

    gpio_config_t cfg = {
        .pin_bit_mask = 1ULL << CONFIG_BLINK_GPIO,
        .mode = GPIO_MODE_OUTPUT,
        .pull_up_en = GPIO_PULLUP_DISABLE,
        .pull_down_en = GPIO_PULLDOWN_DISABLE,
        .intr_type = GPIO_INTR_DISABLE,
    };
    gpio_config(&cfg);

    printf("{\"event\":\"boot\",\"chip\":\"%s\",\"cores\":%d,\"silicon_rev\":%d}\n",
           chip_name(info.model), info.cores, info.revision);
    fflush(stdout);

    bool led = false;
    uint32_t seq = 0;
    while (true) {
        led = !led;
        gpio_set_level(CONFIG_BLINK_GPIO, led);
        printf("{\"event\":\"telemetry\",\"seq\":%lu,\"uptime_ms\":%lld,"
               "\"chip\":\"%s\",\"led\":%s,\"free_heap\":%lu}\n",
               (unsigned long)seq++,
               (long long)(esp_timer_get_time() / 1000),
               chip_name(info.model),
               led ? "true" : "false",
               (unsigned long)heap_caps_get_free_size(MALLOC_CAP_8BIT));
        fflush(stdout);
        vTaskDelay(pdMS_TO_TICKS(1000));
    }
}
