defmodule PriceyWeb.PageController do
  use PriceyWeb, :controller

  def home(conn, _params) do
    render(conn, :home)
  end
end
