package config

type Config struct {
	Prefix string
}

func Load() Config {
	return Config{Prefix: "/v1"}
}
