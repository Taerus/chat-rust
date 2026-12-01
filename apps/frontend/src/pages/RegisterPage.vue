<script setup lang="ts">
import { useRouter } from 'vue-router'
import { reactive, ref } from 'vue'
import { userService } from '@/services/userService'

const router = useRouter()
const loading = ref(false)
const errorMessage = ref<string|null>(null)

const form = reactive({
  login: '',
  displayName: '',
})

const user = ref("");

const fetchUser = async () => {
  console.log("Loading user...")
  const response = await fetch('api/auth/me')

  if (!response.ok) {
    user.value = `Error : ${ response.statusText }`
    return
  }

  const payload = await response.json()

  user.value = payload.username
}
fetchUser()

async function onSubmit() {
  errorMessage.value = null
  loading.value = true

  const { data, error } = await userService.createUser(form.login, form.displayName)
  loading.value = false

  if (error) {
    errorMessage.value = error.message
    return
  }

  router.push(`/profile/${data.login}`)
}
</script>

<template>
<q-page class="flex flex-center padding">
  <q-card style="width: 400px; max-width: 90vw">
    <q-card-section>
      <div class="text-h6">Créer un compte</div>
      <a href="/api/auth/login">Login</a> | <a href="/api/auth/logout">Logout</a>
      <pre>{{ user }}</pre>
    </q-card-section>

    <q-card-section>
      <q-form @submit.prevent="onSubmit" class="q-gutter-md">
        <q-input
          v-model="form.login"
          label="Login *"
          outlined
          dense
          :rules="[val => !!val || 'Le login est requis']"
        />

        <q-input
          v-model="form.displayName"
          label="Nom d’affichage *"
          outlined
          dense
          :rules="[val => !!val || 'Le nom est requis']"
        />

        <q-banner v-if="errorMessage" class="bg-negative text-white rounded-borders">
          {{ errorMessage }}
        </q-banner>

        <div class="row justify-end q-mt-md">
          <q-btn
            label="S’inscrire"
            type="submit"
            color="primary"
            :loading="loading"
          />
        </div>
      </q-form>
    </q-card-section>
  </q-card>
</q-page>
</template>

<style scoped>

</style>