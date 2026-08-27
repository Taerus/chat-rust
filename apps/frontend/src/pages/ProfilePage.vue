<script setup lang="ts">
import { useRoute, useRouter } from 'vue-router'
import { onMounted, ref, watch } from 'vue'
import { UserResponse, userService } from '@/services/userService'

const route = useRoute()
const router = useRouter()

const user = ref<UserResponse | null>(null)
const errorMessage = ref<string | null>(null)
const loading = ref(false)
const searchLogin = ref('')

async function fetchUser(login: string): Promise<void> {
  if (!login) return

  loading.value = true
  errorMessage.value = null
  user.value = null

  const { data, error } = await userService.getUserByLogin(login)
  loading.value = false

  if (error) {
    errorMessage.value = error.message
  } else {
    user.value = data
  }
}

function onSearch(): void {
  if (searchLogin.value.trim()) {
    router.push({
      name: 'profile',
      params: { login: searchLogin.value.trim() }
    })
  }
}

const getLoginFromRoute = () => (Array.isArray(route.params.login) ? route.params.login[0] : route.params.login) ?? ""

onMounted(() => {
  searchLogin.value = getLoginFromRoute()
  fetchUser(searchLogin.value)
})

watch(getLoginFromRoute, (newLogin) => {
  searchLogin.value = newLogin
  fetchUser(searchLogin.value)
})
</script>

<template>
<q-page class="q-pa-md flex flex-center">
  <q-card style="width: 450px; max-width: 90vw">
    <q-card-section>
      <q-input
        v-model="searchLogin"
        label="Rechercher un utilisateur par login"
        outlined
        dense
        @keyup.enter="onSearch"
      >
        <template #append>
          <q-btn icon="search" flat round @click="onSearch" />
        </template>
      </q-input>
    </q-card-section>

    <q-separator />

    <q-card-section v-if="loading" class="text-center">
      <q-spinner color="primary" size="3em" />
    </q-card-section>

    <q-card-section v-else-if="errorMessage" class="text-center">
      <q-icon name="error_outline" color="negative" size="4em" />
      <div class="text-h6 text-negative q-mt-sm">{{ errorMessage }}</div>
    </q-card-section>

    <q-card-section v-else-if="user">
      <div class="text-h5 text-primary text-weight-bold">{{ user.display_name }}</div>
      <div class="text-subtitle1 text-grey-7">@{{ user.login }}</div>

      <q-list class="q-mt-md" separator>
        <q-item-section>
          <q-item-label caption>ID Domain (UUID)</q-item-label>
          <q-item-label class="text-mono">{{ user.id }}</q-item-label>
        </q-item-section>
      </q-list>
    </q-card-section>
  </q-card>
</q-page>
</template>

<style scoped>
.text-mono {
  font-family: monospace;
}
</style>