#include <stdio.h>
#include <stdbool.h>
#include "freertos/FreeRTOS.h"
#include "freertos/task.h"
#include "esp_chip_info.h"
#include "esp_heap_caps.h"
#include "esp_timer.h"
#include "led_strip.h"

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

    // Current Espressif devkits drive the onboard "LED" as a single
    // addressable RGB part (WS2812 protocol) on GPIO 8. A plain GPIO
    // toggle does not light it, which is why this firmware speaks the
    // real protocol instead of assuming a dumb LED.
    led_strip_handle_t strip = NULL;
    led_strip_config_t strip_config = {
        .strip_gpio_num = CONFIG_BLINK_GPIO,
        .max_leds = 1,
        .led_model = LED_MODEL_WS2812,
        .color_component_format = LED_STRIP_COLOR_COMPONENT_FMT_GRB,
        .flags.invert_out = false,
    };
    led_strip_rmt_config_t rmt_config = {
        .clk_src = RMT_CLK_SRC_DEFAULT,
        .resolution_hz = 10 * 1000 * 1000,
        .mem_block_symbols = 0,
        .flags.with_dma = false,
    };
    esp_err_t err = led_strip_new_rmt_device(&strip_config, &rmt_config, &strip);
    if (err != ESP_OK) {
        printf("{\"event\":\"error\",\"what\":\"led_strip_init\",\"code\":%d}\n", err);
        fflush(stdout);
    }

    printf("{\"event\":\"boot\",\"chip\":\"%s\",\"cores\":%d,\"silicon_rev\":%d}\n",
           chip_name(info.model), info.cores, info.revision);
    fflush(stdout);

    bool red_phase = true;
    uint32_t seq = 0;
    while (true) {
        if (strip != NULL) {
            // Alternate red / green at low brightness; clear between
            // phases so a crashed loop reads as a stuck color.
            if (red_phase) {
                led_strip_set_pixel(strip, 0, 32, 0, 0);
            } else {
                led_strip_set_pixel(strip, 0, 0, 32, 0);
            }
            led_strip_refresh(strip);
        }
        printf("{\"event\":\"telemetry\",\"seq\":%lu,\"uptime_ms\":%lld,"
               "\"chip\":\"%s\",\"led\":%s,\"free_heap\":%lu}\n",
               (unsigned long)seq++,
               (long long)(esp_timer_get_time() / 1000),
               chip_name(info.model),
               red_phase ? "true" : "false",
               (unsigned long)heap_caps_get_free_size(MALLOC_CAP_8BIT));
        fflush(stdout);
        red_phase = !red_phase;
        vTaskDelay(pdMS_TO_TICKS(1000));
    }
}
