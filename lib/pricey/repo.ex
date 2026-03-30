defmodule Pricey.Repo do
  use Ecto.Repo,
    otp_app: :pricey,
    adapter: Ecto.Adapters.SQLite3
end
