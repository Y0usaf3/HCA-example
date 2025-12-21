# HCA-example

This project shows how to use the crate.

## How to Clone

first of all, you will have to clone the source code (sorry i couldnt find a way to host this, nest is apparently down so i dont have the choice :pensive:):

1.  **Clone the repository:**
    ```bash
    git clone https://github.com/YoussefDevPro/HCA-example.git
    ```
2.  **Navigate into the project directory:**
    ```bash
    cd HCA-example
    ```

## How to Run

Simply run the commands, but dont forget to setup your hca config file.

1.  **Run the project:**
    ```bash
    cargo run --release
    ```

The application should start and be accessible at `http://localhost:8080`.
Then you can start sniffing your own info :3c.

## hca.toml Configuration

The `hca.toml` file is crucial for the application's authentication process. You need to configure your client credentials obtained from [Hackclubs auth](https://auth.hackclub.com).

Here's an example of `hca.toml`:

```toml
client_id = "YOUR CLIENT ID"
client_secrets = "YOUR CLIENT ID"
redirect_uri = "http://localhost:8080/oauth/callback"
```

do not edit the redirect uri, because then you will have to edit the code and your app config.
