<script lang="ts">
  async function sampleRequest() {
    const res = await fetch("/api/hello");
    const data = await res.json();
    console.log("Response from backend:", data);
  }
</script>

<main class="flex flex-col items-center w-full pt-4 gap-2">
  <h1 class="w-fit">Welcome to a New Project</h1>
  <button
    class="bg-red-300 rounded-xl px-2 py-0.5 w-fit cursor-pointer"
    onclick={sampleRequest}>Test handler</button
  >
</main>
